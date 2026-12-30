"""Exercise the release workflow's shell gates without credentials or publishing."""

from __future__ import annotations

import os
import re
import subprocess
import sys
import tempfile
import textwrap
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github/workflows/release.yml"
IDENTITY_SCRIPT = ROOT / ".github/scripts/check-release-identity.sh"
REMOTE = "https://github.com/sgryjp/commit-msg-lint.git"


def step_script(name: str) -> str:
    text = WORKFLOW.read_text(encoding="utf-8")
    match = re.search(
        rf"(?ms)^      - name: {re.escape(name)}\n.*?"
        r"^        run: \|\n((?:^          [^\n]*\n)+)",
        text,
    )
    if match is None:
        msg = f"missing script for {name}"
        raise AssertionError(msg)
    return textwrap.dedent(match.group(1))


def command(*args: str, cwd: Path, env: dict[str, str] | None = None) -> str:
    return subprocess.run(  # noqa: S603 -- tests supply fixed commands and local paths
        args, cwd=cwd, env=env, check=True, text=True, capture_output=True
    ).stdout.strip()


class ReleaseWorkflowTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.remote = self.root / "remote.git"
        self.repo = self.root / "repo"
        self.repo.mkdir()
        command("git", "init", "--bare", str(self.remote), cwd=self.root)
        command("git", "init", "-b", "main", cwd=self.repo)
        command("git", "config", "user.name", "Test", cwd=self.repo)
        command("git", "config", "user.email", "test@example.invalid", cwd=self.repo)
        (self.repo / "Cargo.toml").write_text('[package]\nversion = "1.2.3"\n')
        command("git", "add", "Cargo.toml", cwd=self.repo)
        command("git", "commit", "-m", "release", cwd=self.repo)
        self.sha = command("git", "rev-parse", "HEAD", cwd=self.repo)
        command("git", "tag", "-a", "1.2.3", "-m", "release", cwd=self.repo)
        command("git", "push", str(self.remote), "main", "1.2.3", cwd=self.repo)
        command(
            "git",
            "config",
            f"url.{self.remote.as_uri()}.insteadOf",
            REMOTE,
            cwd=self.repo,
        )
        python_bin = self.root / "python-bin"
        python_bin.mkdir()
        python = python_bin / "python3"
        python.write_text('#!/bin/sh\nexec "$RELEASE_TEST_PYTHON" "$@"\n')
        python.chmod(0o755)
        self.env = os.environ.copy()
        self.env.update(
            TAG="1.2.3",
            EVENT_SHA=self.sha,
            RELEASE_TEST_PYTHON=sys.executable,
            PATH=f"{python_bin}{os.pathsep}{self.env['PATH']}",
        )

    def run_step(self, name: str, **values: str) -> subprocess.CompletedProcess[str]:
        script = (
            IDENTITY_SCRIPT.read_text(encoding="utf-8")
            if name == "Verify release identity"
            else step_script(name)
        )
        return subprocess.run(  # noqa: S603 -- exercise the checked-in workflow step
            ["bash", "-eo", "pipefail", "-c", script],  # noqa: S607
            cwd=self.repo,
            env=self.env | values,
            text=True,
            capture_output=True,
            check=False,
        )

    def test_release_identity_accepts_annotated_tag_and_main_ancestor(self) -> None:
        (self.repo / "later").write_text("later")
        command("git", "add", "later", cwd=self.repo)
        command("git", "commit", "-m", "later", cwd=self.repo)
        command("git", "push", str(self.remote), "main", cwd=self.repo)
        command("git", "checkout", "--detach", self.sha, cwd=self.repo)
        result = self.run_step("Verify release identity")
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_release_identity_accepts_lightweight_tag(self) -> None:
        command("git", "tag", "-f", "1.2.3", cwd=self.repo)
        command(
            "git", "push", "--force", str(self.remote), "refs/tags/1.2.3", cwd=self.repo
        )
        result = self.run_step("Verify release identity")
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_release_identity_rejects_mismatches_and_missing_remote_tag(self) -> None:
        for env in (
            {"TAG": "1.2.4"},
            {"TAG": "1.2.3/../bad"},
            {"EVENT_SHA": "0" * 40},
        ):
            with self.subTest(env=env):
                self.assertNotEqual(
                    self.run_step("Verify release identity", **env).returncode, 0
                )
        command("git", "push", str(self.remote), ":refs/tags/1.2.3", cwd=self.repo)
        self.assertNotEqual(self.run_step("Verify release identity").returncode, 0)

    def test_release_identity_rejects_moved_tag_and_non_ancestor(self) -> None:
        (self.repo / "later").write_text("later")
        command("git", "add", "later", cwd=self.repo)
        command("git", "commit", "-m", "later", cwd=self.repo)
        later = command("git", "rev-parse", "HEAD", cwd=self.repo)
        command("git", "tag", "-f", "1.2.3", cwd=self.repo)
        command(
            "git", "push", "--force", str(self.remote), "refs/tags/1.2.3", cwd=self.repo
        )
        self.assertNotEqual(self.run_step("Verify release identity").returncode, 0)
        command("git", "checkout", "--detach", self.sha, cwd=self.repo)
        self.assertNotEqual(self.run_step("Verify release identity").returncode, 0)
        command("git", "checkout", "--detach", later, cwd=self.repo)
        self.assertNotEqual(
            self.run_step("Verify release identity", EVENT_SHA=later).returncode, 0
        )

    def test_mode_selection_is_exact_and_never_falls_back(self) -> None:
        output = self.root / "output"
        for bootstrap, expected in (("", "mode=oidc"), ("1.2.3", "mode=bootstrap")):
            with self.subTest(bootstrap=bootstrap):
                output.write_text("")
                result = self.run_step(
                    "Select publishing mode",
                    BOOTSTRAP_VERSION=bootstrap,
                    GITHUB_OUTPUT=str(output),
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(output.read_text().strip(), expected)
        for invalid in ("1.2.30", " 1.2.3", "1.2.3-rc.1"):
            output.write_text("")
            result = self.run_step(
                "Select publishing mode",
                BOOTSTRAP_VERSION=invalid,
                GITHUB_OUTPUT=str(output),
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(output.read_text(), "")

    def test_publish_requires_a_token_and_uses_locked_explicit_registry(self) -> None:
        bindir = self.root / "bin"
        bindir.mkdir()
        cargo = bindir / "cargo"
        cargo.write_text('#!/bin/sh\nprintf "%s\\n" "$@" > "$ARGS_FILE"\n')
        cargo.chmod(0o755)
        args_file = self.root / "args"
        env = {
            "PATH": f"{bindir}{os.pathsep}{self.env['PATH']}",
            "ARGS_FILE": str(args_file),
        }
        for name in ("Publish bootstrap version", "Publish with trusted publishing"):
            with self.subTest(name=name):
                args_file.unlink(missing_ok=True)
                result = self.run_step(name, CARGO_REGISTRY_TOKEN="", **env)
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(args_file.exists())
                dummy = "dummy"
                result = self.run_step(name, CARGO_REGISTRY_TOKEN=dummy, **env)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(
                    args_file.read_text().splitlines(),
                    [
                        "publish",
                        "--locked",
                        "-p",
                        "commit-msg-lint",
                        "--registry",
                        "crates-io",
                    ],
                )

    def test_release_checks_run_before_and_after_creating_the_release(self) -> None:
        text = WORKFLOW.read_text(encoding="utf-8")
        preflight = text.split("  test-release-workflow:\n", 1)[1].split(
            "  build:\n", 1
        )[0]
        release = text.split("  release:\n", 1)[1].split("  verify-binstall:\n", 1)[0]
        publish = text.split("  publish-crates-io:\n", 1)[1]
        self.assertIn("needs: [build, test-release-workflow]", release)
        for job in (preflight, publish):
            with self.subTest(job=job[:40]):
                self.assertIn("bash .github/scripts/check-release-identity.sh", job)
                self.assertIn("python scripts/check_release_versions.py", job)
        self.assertIn(
            "github.event_name == 'push' && github.ref_type == 'tag'", preflight
        )
        self.assertIn("github.repository == 'sgryjp/commit-msg-lint'", preflight)

    def test_workflow_gates_and_authentication_are_explicit(self) -> None:
        text = WORKFLOW.read_text(encoding="utf-8")
        publish = text.split("  publish-crates-io:\n", 1)[1]
        self.assertIn(
            "github.event_name == 'push' && github.ref_type == 'tag'", publish
        )
        self.assertIn("github.server_url == 'https://github.com'", publish)
        self.assertIn("github.repository == 'sgryjp/commit-msg-lint'", publish)
        self.assertIn("needs: verify-binstall", publish)
        self.assertIn("environment: crates-io", publish)
        self.assertIn("contents: read\n      id-token: write", publish)
        self.assertIn(
            "if: steps.mode.outputs.mode == 'oidc'\n"
            "        uses: rust-lang/crates-io-auth-action@"
            "3268eb413133e2960fa4ae0e963ca76380c54cd9",
            publish,
        )
        self.assertIn("if: steps.mode.outputs.mode == 'bootstrap'", publish)
        self.assertIn("secrets.CRATES_IO_BOOTSTRAP_TOKEN", publish)
        self.assertIn("steps.auth.outputs.token", publish)
        self.assertLess(
            publish.index("Verify release identity"),
            publish.index("Authenticate with crates.io"),
        )


if __name__ == "__main__":
    unittest.main()
