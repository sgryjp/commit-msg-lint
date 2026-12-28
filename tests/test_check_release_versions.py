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

### Other setup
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
                    self.assert_failure(path)
            self.put(path, '[package]\nversion = "1.2.3"\n')

    def test_missing_input_files_fail_without_network(self) -> None:
        for path in ("Cargo.toml", "web/Cargo.toml", "README.md", "CHANGELOG.md"):
            with self.subTest(path=path):
                file = self.root / path
                content = file.read_bytes()
                file.unlink()
                self.assert_failure("Cannot read")
                file.write_bytes(content)

    def test_readme_missing_duplicate_or_ambiguous_elements_fail(self) -> None:
        example = README[README.index("```yaml") : README.index("```\n\n### Other") + 3]
        cases = {
            "missing section": README.replace("### pre-commit", "### Hooks"),
            "duplicate section": README + "\n### pre-commit\n",
            "indented duplicate section": README + "\n  ### pre-commit\n",
            "setext duplicate section": README + "\npre-commit\n----------\n",
            "missing example": README.replace(example, ""),
            "duplicate example": README.replace(example, example + "\n" + example),
            "wrong repository": README.replace(
                "sgryjp/commit-msg-lint", "other/commit-msg-lint"
            ),
            "wrong fence": README.replace("```yaml", "```text"),
            "unclosed fence": README.replace("```\n\n### Other", "\n\n### Other"),
            "missing rev": README.replace("    rev: 1.2.3\n", ""),
            "missing space after repo key": README.replace(
                "repo: https:", "repo:https:"
            ),
            "missing space after rev key": README.replace("rev: 1.2.3", "rev:1.2.3"),
            "missing space after id key": README.replace(
                "id: commit-msg-lint", "id:commit-msg-lint"
            ),
            "duplicate rev": README.replace(
                "    rev: 1.2.3\n", "    rev: 1.2.3\n    rev: 1.2.3\n"
            ),
            "flow rev": README.replace("rev: 1.2.3", "rev: [1.2.3]"),
            "missing hooks": README.replace("    hooks:\n", ""),
            "missing id": README.replace("      - id: commit-msg-lint\n", ""),
            "wrong id": README.replace("id: commit-msg-lint", "id: other"),
            "duplicate id": README.replace(
                "      - id: commit-msg-lint\n",
                "      - id: commit-msg-lint\n      - id: commit-msg-lint\n",
            ),
            "wrong indentation": README.replace("      - id:", "    - id:"),
            "invalid root mapping": README.replace("repos:", "repos: []"),
            "misaligned repo properties": README.replace("    rev:", "   rev:").replace(
                "    hooks:", "   hooks:"
            ),
            "extra root property": README.replace("repos:", "other: value\nrepos:"),
            "duplicate repo in example": README.replace(
                "```\n\n### Other",
                "  - repo: https://github.com/sgryjp/commit-msg-lint\n```\n\n### Other",
            ),
        }
        for name, content in cases.items():
            with self.subTest(name=name):
                self.put("README.md", content)
                self.assert_failure("README.md")

    def test_readme_supports_quoted_scalars_and_comments(self) -> None:
        self.put(
            "README.md",
            README.replace("rev: 1.2.3", "rev: '1.2.3' # pinned").replace(
                "id: commit-msg-lint", 'id: "commit-msg-lint"'
            ),
        )
        self.assertEqual(self.run_check(), (0, ""))

    def test_changelog_missing_duplicate_or_ambiguous_elements_fail(self) -> None:
        cases = {
            "missing unreleased": CHANGELOG.replace("## [Unreleased]", "## Upcoming"),
            "duplicate unreleased": CHANGELOG.replace(
                "## [Unreleased]", "## [Unreleased]\n\n## [Unreleased]"
            ),
            "setext duplicate unreleased": CHANGELOG + "\n[Unreleased]\n---\n",
            "ambiguous unreleased": CHANGELOG.replace(
                "## [Unreleased]", "## [Unreleased] - next"
            ),
            "release before unreleased": CHANGELOG.replace(
                "## [Unreleased]", "## [1.2.4]\n\n## [Unreleased]"
            ),
            "duplicate older release": CHANGELOG + "\n## [1.2.2]\n",
            "missing latest": CHANGELOG.replace("## [1.2.3] - 2026-01-01", "## Notes"),
            "intervening heading": CHANGELOG.replace(
                "## [1.2.3]", "## Notes\n\n## [1.2.3]"
            ),
            "duplicate latest": CHANGELOG.replace("## [1.2.2]", "## [1.2.3]"),
            "missing link": CHANGELOG.replace("[Unreleased]:", "[Upcoming]:"),
            "duplicate link": CHANGELOG + "[unreleased]: https://example.invalid\n",
            "normalized duplicate link": CHANGELOG
            + "[ Unreleased ]: https://example.invalid\n",
            "wrong link host": CHANGELOG.replace(
                "github.com/sgryjp", "example.invalid/sgryjp"
            ),
            "wrong link end": CHANGELOG.replace("...HEAD", "...main"),
            "link title": CHANGELOG.replace("...HEAD", '...HEAD "title"'),
            "inline comment in link": CHANGELOG.replace(
                "...HEAD", "...HEAD<!-- note -->"
            ),
            "comment before link destination": CHANGELOG.replace(
                "[Unreleased]: https:", "[Unreleased]: <!-- note -->https:"
            ),
            "multiline comment in heading": CHANGELOG.replace(
                "## [Unreleased]", "## [Unreleased] <!-- note\n-->"
            ),
        }
        for name, content in cases.items():
            with self.subTest(name=name):
                self.put("CHANGELOG.md", content)
                self.assert_failure("CHANGELOG.md")

    def test_fenced_headings_and_links_do_not_count(self) -> None:
        self.put(
            "CHANGELOG.md",
            CHANGELOG + "\n```md\n## [Unreleased]\n[Unreleased]: fake\n```\n",
        )
        self.put("README.md", README + "\n```md\n### pre-commit\n```\n")
        self.assertEqual(self.run_check(), (0, ""))

    def test_commented_out_readme_section_or_example_does_not_count(self) -> None:
        section = README[README.index("### pre-commit") : README.index("### Other")]
        example = README[README.index("```yaml") : README.index("```\n\n### Other") + 3]
        for name, content in {
            "section": README.replace(section, "<!--\n" + section + "-->\n"),
            "example": README.replace(example, "<!--\n" + example + "\n-->"),
            "inline heading": README.replace(
                "### pre-commit", "<!-- ### pre-commit -->"
            ),
            "unclosed comment": README + "\n<!-- unfinished\n",
        }.items():
            with self.subTest(name=name):
                self.put("README.md", content)
                self.assert_failure("README.md")

    def test_commented_out_changelog_headings_and_link_do_not_count(self) -> None:
        unreleased = "## [Unreleased]"
        release = "## [1.2.3] - 2026-01-01"
        link = "[Unreleased]: https://github.com/sgryjp/commit-msg-lint/compare/1.2.3...HEAD"
        for name, content in {
            "unreleased": CHANGELOG.replace(
                unreleased, "<!--\n" + unreleased + "\n-->"
            ),
            "latest": CHANGELOG.replace(release, "<!--\n" + release + "\n-->"),
            "compare link": CHANGELOG.replace(link, "<!--\n" + link + "\n-->"),
            "inline unreleased": CHANGELOG.replace(
                unreleased, "<!-- " + unreleased + " -->"
            ),
            "inline link": CHANGELOG.replace(link, "<!-- " + link + " -->"),
            "unclosed comment": CHANGELOG + "\n<!-- unfinished\n",
        }.items():
            with self.subTest(name=name):
                self.put("CHANGELOG.md", content)
                self.assert_failure("CHANGELOG.md")

    def test_hidden_correct_references_cannot_mask_visible_mismatches(self) -> None:
        example = README[README.index("```yaml") : README.index("```\n\n### Other") + 3]
        self.put(
            "README.md",
            README.replace("rev: 1.2.3", "rev: 1.2.2").replace(
                "### Other", "<!--\n" + example + "\n-->\n\n### Other"
            ),
        )
        self.assert_failure("README.md pre-commit rev")
        self.put("README.md", README)
        link = (
            "[Unreleased]: https://github.com/sgryjp/commit-msg-lint/compare/"
            "1.2.3...HEAD"
        )
        self.put(
            "CHANGELOG.md",
            CHANGELOG.replace(
                link, "<!--\n" + link + "\n-->\n" + link.replace("1.2.3", "1.2.2")
            ),
        )
        self.assert_failure("compare start")

    def test_html_comments_and_code_fences_do_not_create_false_duplicates(self) -> None:
        self.put(
            "README.md",
            README.replace("### pre-commit", "### pre-commit <!-- setup -->").replace(
                "    hooks:", "    # <!-- unclosed literal in YAML fence\n    hooks:"
            )
            + "\n<!--\n### pre-commit\n```yaml\nignored\n```\n-->\n"
            + "\nText with inline code `<!--` and escaped \\<!--.\n"
            + "\n```text\n<!-- unclosed literal inside code\n```\n",
        )
        self.put(
            "CHANGELOG.md",
            CHANGELOG.replace("## [Unreleased]", "## [Unreleased] <!-- upcoming -->")
            + "\n<!--\n## [Unreleased]\n[Unreleased]: fake\n-->\n"
            + "\n```text\n<!-- unclosed literal inside code\n```\n",
        )
        self.assertEqual(self.run_check(), (0, ""))

    def test_markdown_on_comment_closing_line_is_not_a_visible_heading(self) -> None:
        self.put(
            "README.md",
            README.replace("### pre-commit", "<!-- hidden\n-->### pre-commit"),
        )
        self.assert_failure("README.md")

    def test_raw_html_blocks_cannot_hide_release_references(self) -> None:
        example = README[README.index("```yaml") : README.index("```\n\n### Other") + 3]
        link = (
            "[Unreleased]: https://github.com/sgryjp/commit-msg-lint/compare/"
            "1.2.3...HEAD"
        )
        for path, content in (
            ("README.md", README.replace(example, "<div>\n" + example + "\n</div>")),
            (
                "README.md",
                README.replace(
                    example, '<DIV class="example">\n' + example + "\n</DIV>"
                ),
            ),
            ("CHANGELOG.md", CHANGELOG.replace(link, "<div>\n" + link + "\n</div>")),
            (
                "CHANGELOG.md",
                CHANGELOG.replace(link, "<script>\n" + link + "\n</script>"),
            ),
            (
                "CHANGELOG.md",
                CHANGELOG.replace(link, "<![CDATA[\n" + link + "\n]]>"),
            ),
        ):
            with self.subTest(path=path, content=content):
                self.put(path, content)
                self.assert_failure("HTML")
                self.put(path, README if path == "README.md" else CHANGELOG)

    def test_unreleased_link_definition_cannot_interrupt_a_paragraph(self) -> None:
        for prefix in (
            "A paragraph\n",
            "A paragraph\n[other]: https://example.com\n",
            "[other]: https://example.com<!-- comment -->\n",
        ):
            with self.subTest(prefix=prefix):
                self.put(
                    "CHANGELOG.md",
                    CHANGELOG.replace(
                        "\n[Unreleased]:", "\n" + prefix + "[Unreleased]:"
                    ),
                )
                self.assert_failure("CHANGELOG.md")

    def test_unreleased_link_accepts_definitions_and_block_boundaries(self) -> None:
        for prefix in (
            "[other]: https://example.com\n",
            "## Notes\n",
            "```text\nexample\n```\n",
        ):
            with self.subTest(prefix=prefix):
                self.put(
                    "CHANGELOG.md",
                    CHANGELOG.replace("[Unreleased]:", prefix + "[Unreleased]:"),
                )
                self.assertEqual(self.run_check(), (0, ""))

    def test_raw_html_is_rejected_even_when_unrelated_to_release_data(self) -> None:
        self.put("README.md", README + "\n<div>Unrelated HTML</div>\n")
        self.assert_failure("unsupported raw HTML block")

    def test_html_tags_inside_fenced_code_are_not_html_blocks(self) -> None:
        self.put("README.md", README + "\n```html\n<div>\n</div>\n```\n")
        self.put("CHANGELOG.md", CHANGELOG + "\n```html\n<div>\n</div>\n```\n")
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
