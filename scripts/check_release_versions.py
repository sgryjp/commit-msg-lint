#!/usr/bin/env python3
"""Check the release references maintained alongside the Cargo package version."""

# ruff: noqa: TRY003 -- errors include contextual, actionable diagnostics

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPOSITORY = "https://github.com/sgryjp/commit-msg-lint"
REMOTE_TIMEOUT = 15
SEMVER = re.compile(
    r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
    r"(?:-(?:0|[1-9][0-9]*|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*)"
    r"(?:\.(?:0|[1-9][0-9]*|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*))*)?"
    r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
)


class CheckError(Exception):
    """A release reference is missing, ambiguous, invalid, or inconsistent."""


def read_text(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except (OSError, UnicodeError) as error:
        raise CheckError(f"Cannot read {path}: {error}") from error


def package_version(path: Path) -> str:
    try:
        data = tomllib.loads(read_text(path))
    except tomllib.TOMLDecodeError as error:
        raise CheckError(f"Invalid TOML in {path}: {error}") from error
    package = data.get("package")
    version = package.get("version") if isinstance(package, dict) else None
    if not isinstance(version, str) or not SEMVER.fullmatch(version):
        raise CheckError(f"{path}: [package].version must be a valid SemVer string")
    return version


def readme_version(text: str) -> str:
    lines = text.splitlines()
    repos = [
        (index, match.group(1))
        for index, line in enumerate(lines)
        if (match := re.fullmatch(rf"( +)- repo: {re.escape(REPOSITORY)}", line))
    ]
    if len(repos) != 1:
        raise CheckError("README.md: expected exactly one canonical repo line")
    index, indent = repos[0]
    rev = (
        re.fullmatch(rf"{indent}  rev: (\S+)", lines[index + 1])
        if index + 1 < len(lines)
        else None
    )
    if not rev:
        raise CheckError("README.md: expected a rev line immediately after the repo")
    return rev.group(1)


def changelog_version(text: str) -> tuple[str, str]:
    lines = text.splitlines()
    headings = [line for line in lines if line.startswith("## ")]
    if headings.count("## [Unreleased]") != 1:
        raise CheckError("CHANGELOG.md: expected exactly one [Unreleased] heading")
    position = headings.index("## [Unreleased]")
    if any(
        (match := re.match(r"## \[([^\]]+)\]", heading))
        and SEMVER.fullmatch(match.group(1))
        for heading in headings[:position]
    ):
        raise CheckError("CHANGELOG.md: release heading before [Unreleased]")
    if position + 1 >= len(headings):
        raise CheckError("CHANGELOG.md: missing release heading after [Unreleased]")
    release = re.fullmatch(
        r"## \[([^\]]+)\] - \d{4}-\d{2}-\d{2}", headings[position + 1]
    )
    if not release or not SEMVER.fullmatch(release.group(1)):
        raise CheckError("CHANGELOG.md: invalid release heading after [Unreleased]")
    links = [line for line in lines if line.startswith("[Unreleased]:")]
    if len(links) != 1:
        raise CheckError("CHANGELOG.md: expected exactly one [Unreleased] compare link")
    link = re.fullmatch(
        rf"\[Unreleased\]: {re.escape(REPOSITORY)}/compare/(\S+)\.\.\.HEAD",
        links[0],
    )
    if not link:
        raise CheckError("CHANGELOG.md: invalid [Unreleased] compare link")
    return release.group(1), link.group(1)


def warn(message: str) -> None:
    print(f"Warning: {message}", file=sys.stderr)
    if os.environ.get("GITHUB_ACTIONS") == "true":
        escaped = message.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
        print(f"::warning::{escaped}", file=sys.stderr)


def check_remote_tag(version: str) -> None:
    ref = f"refs/tags/{version}"
    env = os.environ.copy()
    env.update(GIT_TERMINAL_PROMPT="0", GCM_INTERACTIVE="never")
    try:
        result = subprocess.run(  # noqa: S603 -- fixed argv and validated version; no shell
            ["git", "ls-remote", "--tags", "--refs", REPOSITORY, ref],  # noqa: S607 -- resolve Git through PATH
            capture_output=True,
            text=True,
            check=False,
            timeout=REMOTE_TIMEOUT,
            env=env,
        )
    except (OSError, subprocess.TimeoutExpired, UnicodeError) as error:
        warn(f"Cannot verify remote tag {version}: {error}")
        return
    if result.returncode:
        warn(
            f"Cannot verify remote tag {version}: "
            f"git ls-remote exited {result.returncode}"
        )
    elif not any(
        len(parts := line.split("\t")) == 2 and parts[1] == ref
        for line in result.stdout.splitlines()
    ):
        warn(f"Remote tag {version} is absent from {REPOSITORY}")


def check(root: Path, *, remote: bool = False) -> int:
    try:
        version = package_version(root / "Cargo.toml")
        web = package_version(root / "web" / "Cargo.toml")
        readme = readme_version(read_text(root / "README.md"))
        latest, compare = changelog_version(read_text(root / "CHANGELOG.md"))
        mismatches = [
            (name, actual)
            for name, actual in (
                ("web/Cargo.toml [package].version", web),
                ("README.md pre-commit rev", readme),
                ("CHANGELOG.md latest heading", latest),
                ("CHANGELOG.md [Unreleased] compare start", compare),
            )
            if actual != version
        ]
        if mismatches:
            for name, actual in mismatches:
                print(
                    f"{name}: expected {version!r}, found {actual!r}", file=sys.stderr
                )
            return 1
    except CheckError as error:
        print(f"Error: {error}", file=sys.stderr)
        return 1
    if remote:
        check_remote_tag(version)
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check-remote-tag",
        action="store_true",
        help="warn if the canonical remote release tag is absent or unverifiable",
    )
    args = parser.parse_args()
    return check(ROOT, remote=args.check_remote_tag)


if __name__ == "__main__":
    sys.exit(main())
