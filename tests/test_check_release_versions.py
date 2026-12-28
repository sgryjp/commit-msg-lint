from __future__ import annotations

import contextlib
import io
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from scripts import check_release_versions as checker

ROOT = Path(__file__).resolve().parents[1]
README = """# Project

### pre-commit

```yaml
repos:
  - repo: https://github.com/sgryjp/commit-msg-lint
    rev: 1.2.3
    hooks:
      - id: commit-msg-lint
```
"""
CHANGELOG = """# Changelog

## [Unreleased]

### Changed

## [1.2.3] - 2026-01-01

## [1.2.2] - 2025-01-01

[Unreleased]: https://github.com/sgryjp/commit-msg-lint/compare/1.2.3...HEAD
"""


class ReleaseVersionTests(unittest.TestCase):
    def setUp(self) -> None:
        directory = tempfile.TemporaryDirectory(prefix="release versions ")
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        (self.root / "web").mkdir()
        self.put("Cargo.toml", '[package]\nversion = "1.2.3"\n')
        self.put("web/Cargo.toml", '[package]\nversion = "1.2.3"\n')
        self.put("README.md", README)
        self.put("CHANGELOG.md", CHANGELOG)

    def put(self, path: str, text: str) -> None:
        (self.root / path).write_text(text, encoding="utf-8")

    def run_check(self, *, remote: bool = False) -> tuple[int, str]:
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            result = checker.check(self.root, remote=remote)
        return result, stderr.getvalue()

    def assert_failure(self, expected: str) -> None:
        with patch.object(checker.subprocess, "run") as run:
            result, message = self.run_check(remote=True)
        self.assertEqual(result, 1, message)
        self.assertIn(expected, message)
        run.assert_not_called()

    def test_consistent_files_pass_without_network(self) -> None:
        with patch.object(checker.subprocess, "run") as run:
            self.assertEqual(self.run_check(), (0, ""))
        run.assert_not_called()

    def test_actual_repository_release_references_are_consistent(self) -> None:
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            result = checker.check(ROOT)
        self.assertEqual(result, 0, stderr.getvalue())

    def test_each_mismatch_fails_without_network(self) -> None:
        cases = [
            ("web/Cargo.toml", '[package]\nversion = "1.2.2"\n', "web/Cargo.toml"),
            (
                "README.md",
                README.replace("rev: 1.2.3", "rev: 1.2.2"),
                "README.md pre-commit rev",
            ),
            (
                "CHANGELOG.md",
                CHANGELOG.replace("[1.2.3] -", "[1.2.4] -"),
                "latest heading",
            ),
            (
                "CHANGELOG.md",
                CHANGELOG.replace("compare/1.2.3...HEAD", "compare/1.2.2...HEAD"),
                "compare start",
            ),
        ]
        for path, content, expected in cases:
            with self.subTest(path=path, expected=expected):
                self.put(path, content)
                self.assert_failure(expected)
                self.put(
                    path,
                    {
                        "web/Cargo.toml": '[package]\nversion = "1.2.3"\n',
                        "README.md": README,
                        "CHANGELOG.md": CHANGELOG,
                    }[path],
                )

    def test_prerelease_with_build_metadata_is_compared_exactly(self) -> None:
        version = "1.2.3-rc.1+build.2"
        self.put("Cargo.toml", f'[package]\nversion = "{version}"\n')
        self.put("web/Cargo.toml", f'[package]\nversion = "{version}"\n')
        self.put("README.md", README.replace("1.2.3", version))
        self.put("CHANGELOG.md", CHANGELOG.replace("1.2.3", version))
        self.assertEqual(self.run_check(), (0, ""))

    def test_readme_rev_is_compared_in_full_not_as_a_version_prefix(self) -> None:
        for version in ("1.2.30", "1.2.3-rc.1", "1.2.3+build.1", "1.2.3#extra"):
            with self.subTest(version=version):
                self.put("README.md", README.replace("rev: 1.2.3", f"rev: {version}"))
                self.assert_failure("README.md pre-commit rev")

    def test_missing_invalid_or_ambiguous_toml_fails(self) -> None:
        for path in ("Cargo.toml", "web/Cargo.toml"):
            for content in (
                "not toml",
                '[package]\nversion = "1.2.3"\nversion = "1.2.3"\n',
                '[package]\nname = "x"\n',
                "[package]\nversion = 42\n",
                '[package]\nversion = "1.2.3*"\n',
                '[package]\nversion = "01.2.3"\n',
                '[package]\nversion = "1.2.3-alpha.01"\n',
            ):
                with self.subTest(path=path, content=content):
                    self.put(path, content)
                    self.assert_failure(str(self.root / path))
            self.put(path, '[package]\nversion = "1.2.3"\n')

    def test_missing_input_files_fail_without_network(self) -> None:
        for path in ("Cargo.toml", "web/Cargo.toml", "README.md", "CHANGELOG.md"):
            with self.subTest(path=path):
                file = self.root / path
                content = file.read_bytes()
                file.unlink()
                self.assert_failure("Cannot read")
                file.write_bytes(content)

    def test_missing_or_duplicate_readme_repo_and_missing_rev_fail(self) -> None:
        repo = "  - repo: https://github.com/sgryjp/commit-msg-lint\n"
        cases = {
            "missing repo": README.replace(repo, ""),
            "different repo": README.replace("sgryjp/commit-msg-lint", "other/project"),
            "duplicate repo": README + repo,
            "missing rev": README.replace("    rev: 1.2.3\n", ""),
            "intervening line": README.replace(repo, repo + "    # revision\n"),
            "wrong indent": README.replace("    rev:", "   rev:"),
            "empty rev": README.replace("rev: 1.2.3", "rev: "),
        }
        for name, content in cases.items():
            with self.subTest(name=name):
                self.put("README.md", content)
                self.assert_failure("README.md")

    def test_missing_duplicate_or_invalid_changelog_references_fail(self) -> None:
        cases = {
            "missing unreleased": CHANGELOG.replace("## [Unreleased]", "## Upcoming"),
            "duplicate unreleased": CHANGELOG.replace(
                "## [Unreleased]", "## [Unreleased]\n\n## [Unreleased]"
            ),
            "release before unreleased": CHANGELOG.replace(
                "## [Unreleased]", "## [1.2.4] - 2026-01-01\n\n## [Unreleased]"
            ),
            "missing latest": CHANGELOG.replace("## [1.2.3] - 2026-01-01", "## Notes"),
            "intervening heading": CHANGELOG.replace(
                "## [1.2.3]", "## Notes\n\n## [1.2.3]"
            ),
            "invalid version": CHANGELOG.replace("[1.2.3] -", "[01.2.3] -"),
            "missing date": CHANGELOG.replace("[1.2.3] - 2026-01-01", "[1.2.3]"),
            "missing link": CHANGELOG.replace("[Unreleased]:", "[Upcoming]:"),
            "duplicate link": CHANGELOG + "[Unreleased]: https://example.invalid\n",
            "wrong link host": CHANGELOG.replace(
                "github.com/sgryjp", "example.invalid/sgryjp"
            ),
            "wrong link end": CHANGELOG.replace("...HEAD", "...main"),
            "link title": CHANGELOG.replace("...HEAD", '...HEAD "title"'),
        }
        for name, content in cases.items():
            with self.subTest(name=name):
                self.put("CHANGELOG.md", content)
                self.assert_failure("CHANGELOG.md")

    def test_readme_and_changelog_accept_lf_and_crlf(self) -> None:
        for newline in ("\n", "\r\n"):
            with self.subTest(newline=repr(newline)):
                self.assertEqual(
                    checker.readme_version(README.replace("\n", newline)), "1.2.3"
                )
                self.assertEqual(
                    checker.changelog_version(CHANGELOG.replace("\n", newline)),
                    ("1.2.3", "1.2.3"),
                )

    def test_checks_match_text_without_interpreting_markdown_or_yaml(self) -> None:
        self.put("README.md", "<!--\n" + README.replace("```yaml", "```text") + "\n-->")
        self.put("CHANGELOG.md", "<!--\n" + CHANGELOG + "\n-->")
        self.assertEqual(self.run_check(), (0, ""))

    def test_unrelated_raw_html_does_not_prevent_version_checks(self) -> None:
        self.put("README.md", README + "\n<div>Example</div>\n")
        self.put("CHANGELOG.md", CHANGELOG + "\n<div>Notes</div>\n")
        self.assertEqual(self.run_check(), (0, ""))

    def test_remote_exact_tag_passes(self) -> None:
        completed = subprocess.CompletedProcess([], 0, "abc\trefs/tags/1.2.3\n", "")
        with patch.object(checker.subprocess, "run", return_value=completed) as run:
            self.assertEqual(self.run_check(remote=True), (0, ""))
        args, kwargs = run.call_args
        self.assertEqual(
            args[0],
            [
                "git",
                "ls-remote",
                "--tags",
                "--refs",
                checker.REPOSITORY,
                "refs/tags/1.2.3",
            ],
        )
        self.assertEqual(kwargs["timeout"], checker.REMOTE_TIMEOUT)
        self.assertFalse(kwargs["check"])
        self.assertEqual(kwargs["env"]["GIT_TERMINAL_PROMPT"], "0")
        self.assertNotIn("shell", kwargs)

    def test_remote_missing_tag_warns_even_if_other_ref_matches_partially(self) -> None:
        for output in ("", "abc\trefs/tags/1.2.30\n", "abc\trefs/tags/1.2.3^{}\n"):
            with (
                self.subTest(output=output),
                patch.object(
                    checker.subprocess,
                    "run",
                    return_value=subprocess.CompletedProcess([], 0, output, ""),
                ),
                patch.dict(os.environ, {"GITHUB_ACTIONS": "false"}),
            ):
                result, message = self.run_check(remote=True)
                self.assertEqual(result, 0)
                self.assertIn("Warning:", message)
                self.assertIn("absent", message)
                self.assertNotIn("::warning::", message)

    def test_missing_remote_tag_also_emits_actions_annotation(self) -> None:
        with (
            patch.dict(os.environ, {"GITHUB_ACTIONS": "true"}),
            patch.object(
                checker.subprocess,
                "run",
                return_value=subprocess.CompletedProcess([], 0, "", ""),
            ),
        ):
            result, message = self.run_check(remote=True)
        self.assertEqual(result, 0)
        self.assertIn("Warning: Remote tag 1.2.3 is absent", message)
        self.assertIn("::warning::Remote tag 1.2.3 is absent", message)

    def test_remote_unreachable_and_timeout_warn_with_actions_annotation(self) -> None:
        outcomes = [
            subprocess.CompletedProcess([], 128, "", "offline"),
            OSError("git unavailable"),
            subprocess.TimeoutExpired("git", 15),
        ]
        for outcome in outcomes:
            with (
                self.subTest(outcome=outcome),
                patch.dict(os.environ, {"GITHUB_ACTIONS": "true"}),
            ):
                with patch.object(
                    checker.subprocess,
                    "run",
                    side_effect=outcome if isinstance(outcome, Exception) else None,
                    return_value=outcome,
                ):
                    result, message = self.run_check(remote=True)
                self.assertEqual(result, 0)
                self.assertIn("Warning: Cannot verify", message)
                self.assertIn("::warning::Cannot verify", message)
                self.assertNotIn("absent", message)

    def test_github_actions_annotation_escapes_control_characters(self) -> None:
        stderr = io.StringIO()
        with (
            patch.dict(os.environ, {"GITHUB_ACTIONS": "true"}),
            contextlib.redirect_stderr(stderr),
        ):
            checker.warn("offline 100%\ntry again\r")
        self.assertIn("::warning::offline 100%25%0Atry again%0D", stderr.getvalue())

    def test_cli_flag_enables_remote_check(self) -> None:
        with (
            patch.object(
                sys, "argv", ["check_release_versions.py", "--check-remote-tag"]
            ),
            patch.object(checker, "ROOT", self.root),
            patch.object(checker, "check_remote_tag") as remote,
        ):
            self.assertEqual(checker.main(), 0)
        remote.assert_called_once_with("1.2.3")

    def test_cli_exits_nonzero_for_actual_inconsistent_files(self) -> None:
        self.put("README.md", README.replace("rev: 1.2.3", "rev: 1.0.0"))
        program = (
            "from pathlib import Path; import sys; "
            "from scripts import check_release_versions as c; "
            "c.ROOT = Path(sys.argv.pop(1)); sys.exit(c.main())"
        )
        result = subprocess.run(  # noqa: S603 -- fixed interpreter and temporary path
            [sys.executable, "-B", "-c", program, str(self.root)],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 1)
        self.assertIn("README.md", result.stderr)


if __name__ == "__main__":
    unittest.main()
