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
HEADING = re.compile(r"^ {0,3}(#{1,6})[ \t]+(.+?)[ \t]*#*[ \t]*$")
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
HTML_BLOCK = re.compile(r"^ {0,3}(?:</?[A-Za-z][A-Za-z0-9-]*(?=[ \t/>]|$)|<\?|<!)")
SIMPLE_REFERENCE = re.compile(
    r" {0,3}\[[A-Za-z0-9][A-Za-z0-9_. -]*\]:[ \t]+"
    r"[A-Za-z0-9._~:/?#@!$&*+,;=%-]+[ \t]*"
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


def mask_html_comments(line: str, in_comment: bool) -> tuple[str, bool]:
    """Hide comment text without shifting Markdown syntax on the line."""
    masked = list(line)
    index = 0
    while index < len(line):
        if in_comment:
            end = line.find("-->", index)
            end = len(line) if end == -1 else end + 3
            masked[index:end] = " " * (end - index)
            in_comment = not line[index:end].endswith("-->")
            index = end
        elif line[index] == "\\" and index + 1 < len(line):
            index += 2
        elif line[index] == "`":
            marker_len = len(line[index:]) - len(line[index:].lstrip("`"))
            marker = "`" * marker_len
            end = re.search(rf"(?<!`){marker}(?!`)", line[index + marker_len :])
            index += marker_len + (end.end() if end else 0)
        elif line.startswith("<!--", index):
            in_comment = True
        else:
            index += 1
    return "".join(masked), in_comment


def markdown_parts(  # noqa: C901 -- track fenced code and HTML comment states together
    text: str, source: str
) -> tuple[list[tuple[int, int, str]], list[tuple[int, int, str, str]], list[str]]:
    headings = []
    fences = []
    lines = text.splitlines()
    visible = lines.copy()
    opening = None
    in_comment = False
    previous = None
    for index, line in enumerate(lines):
        if opening is not None:
            start, marker, info = opening
            if re.fullmatch(
                rf" {{0,3}}{re.escape(marker[0])}{{{len(marker)},}}[ \t]*", line
            ):
                fences.append((start, index, info, "\n".join(lines[start + 1 : index])))
                opening = None
            continue
        fence = FENCE.match(line) if not in_comment else None
        if fence:
            opening = (index, fence.group(1), fence.group(2).strip())
            previous = None
            continue
        continuing_comment = in_comment
        line, in_comment = mask_html_comments(line, in_comment)
        # A line closing a multiline comment belongs to the HTML block.
        if continuing_comment:
            line = ""
        visible[index] = line
        # Raw HTML blocks suppress Markdown; their extent is deliberately not guessed.
        if HTML_BLOCK.match(line):
            raise CheckError(f"{source}: unsupported raw HTML block")
        heading = HEADING.match(line)
        underline = re.fullmatch(r" {0,3}(=+|-+)[ \t]*", line)
        if heading:
            if in_comment:
                raise CheckError(f"{source}: HTML comment spans a Markdown heading")
            headings.append((index, len(heading.group(1)), heading.group(2).strip()))
            previous = None
        elif underline and previous is not None:
            headings.append(
                (index - 1, 1 if underline.group(1)[0] == "=" else 2, previous)
            )
            previous = None
        else:
            previous = line.strip() or None
    if opening is not None:
        raise CheckError(f"{source}: unclosed Markdown code fence")
    if in_comment:
        raise CheckError(f"{source}: unclosed HTML comment")
    return headings, fences, visible


def scalar(value: str) -> str | None:
    """Accept only simple YAML scalars; reject syntax needing a YAML parser."""
    value = value.strip()
    match = re.fullmatch(
        r"""(?:"([^"\\]*)"|'([^']*)'|([^\s#'"\[\]{},&*!|>@`]+))(?:\s+#.*)?""", value
    )
    if not match:
        return None
    return next(part for part in match.groups() if part is not None)


def readme_version(text: str) -> str:
    headings, fences, _ = markdown_parts(text, "README.md")
    sections = [
        (index, level)
        for index, level, title in headings
        if title.casefold() == "pre-commit"
    ]
    if len(sections) != 1:
        raise CheckError("README.md: expected exactly one pre-commit section")
    start, level = sections[0]
    end = next(
        (index for index, depth, _ in headings if index > start and depth <= level),
        len(text.splitlines()),
    )
    examples = [
        (info, body)
        for first, last, info, body in fences
        if start < first < last < end and REPOSITORY in body
    ]
    if len(examples) != 1 or examples[0][1].count(REPOSITORY) != 1:
        raise CheckError(
            "README.md: expected exactly one canonical pre-commit repository example"
        )
    info, body = examples[0]
    if info.casefold() not in {"yaml", "yml"}:
        raise CheckError("README.md: pre-commit example must be a YAML code fence")
    return example_version(body)


def example_version(body: str) -> str:
    # Reject unsupported YAML rather than guessing whether it changes this example.
    lines = [
        line
        for line in body.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]
    if len(lines) != 5 or not re.fullmatch(r"repos:[ \t]*(?:#.*)?", lines[0]):
        raise CheckError(
            "README.md: expected a simple repos example with one repo, rev and hook id"
        )
    repo = re.fullmatch(r"( *- +)repo:[ \t]+(.*)", lines[1])
    if not repo or scalar(repo.group(2)) != REPOSITORY:
        raise CheckError("README.md: expected one unambiguous canonical repo entry")
    entries = [
        (len(line) - len(line.lstrip(" ")), line.lstrip(" ")) for line in lines[2:]
    ]
    (rev_indent, rev), (hooks_indent, hooks), (id_indent, hook_id) = entries
    rev_match = re.fullmatch(r"rev:[ \t]+(.*)", rev)
    id_match = re.fullmatch(r"- +id:[ \t]+(.*)", hook_id)
    if (
        rev_indent != len(repo.group(1))
        or rev_indent != hooks_indent
        or id_indent <= hooks_indent
        or not rev_match
        or not re.fullmatch(r"hooks:[ \t]*(?:#.*)?", hooks)
        or not id_match
        or scalar(id_match.group(1)) != "commit-msg-lint"
    ):
        raise CheckError(
            "README.md: ambiguous or invalid rev, hooks list, "
            "or commit-msg-lint hook id"
        )
    version = scalar(rev_match.group(1))
    if version is None:
        raise CheckError("README.md: rev must be a simple version scalar")
    return version


def reference_has_block_boundary(
    index: int,
    visible: list[str],
    original: list[str],
    headings: list[tuple[int, int, str]],
    fences: list[tuple[int, int, str, str]],
) -> bool:
    # Only skip definitions that can be recognized without parsing Markdown.
    index -= 1
    while (
        index >= 0
        and visible[index] == original[index]
        and SIMPLE_REFERENCE.fullmatch(visible[index])
    ):
        index -= 1
    if index < 0 or not visible[index].strip():
        return True
    heading_lines = {line for line, _, _ in headings}
    return (
        index in heading_lines
        or (
            index - 1 in heading_lines
            and re.fullmatch(r" {0,3}(?:=+|-+)[ \t]*", visible[index]) is not None
        )
        or any(index == end for _, end, _, _ in fences)
    )


def changelog_version(text: str) -> tuple[str, str]:  # noqa: C901 -- validate headings and link together
    headings, fences, visible = markdown_parts(text, "CHANGELOG.md")
    level_two = [(index, title) for index, level, title in headings if level == 2]
    unreleased = [
        i
        for i, (_, title) in enumerate(level_two)
        if re.match(r"\[\s*Unreleased\s*\]", title, re.IGNORECASE)
    ]
    if len(unreleased) != 1:
        raise CheckError("CHANGELOG.md: expected exactly one [Unreleased] heading")
    position = unreleased[0]
    if not re.fullmatch(r"\[\s*Unreleased\s*\]", level_two[position][1], re.IGNORECASE):
        raise CheckError("CHANGELOG.md: ambiguous [Unreleased] heading")
    if any(
        (item := re.match(r"\[([^\]]+)\]", title)) and SEMVER.fullmatch(item.group(1))
        for _, title in level_two[:position]
    ):
        raise CheckError("CHANGELOG.md: release heading before [Unreleased]")
    if position + 1 >= len(level_two):
        raise CheckError(
            "CHANGELOG.md: missing release heading immediately after [Unreleased]"
        )
    match = re.fullmatch(r"\[([^\]]+)\](?:[ \t]+-.*)?", level_two[position + 1][1])
    if not match or not SEMVER.fullmatch(match.group(1)):
        raise CheckError(
            "CHANGELOG.md: invalid release heading immediately after [Unreleased]"
        )
    latest = match.group(1)
    version_titles = [
        item.group(1)
        for _, title in level_two
        if (item := re.match(r"\[([^\]]+)\]", title))
        and SEMVER.fullmatch(item.group(1))
    ]
    if len(version_titles) != len(set(version_titles)):
        raise CheckError("CHANGELOG.md: duplicate release heading")
    fenced_lines = {
        index for start, end, _, _ in fences for index in range(start, end + 1)
    }
    links = [
        (index, line)
        for index, line in enumerate(visible)
        if index not in fenced_lines
        and re.match(r"^ {0,3}\[\s*Unreleased\s*\]:", line, re.IGNORECASE)
    ]
    if len(links) != 1:
        raise CheckError("CHANGELOG.md: expected exactly one [Unreleased] compare link")
    link_index, link_text = links[0]
    original = text.splitlines()
    if link_text != original[link_index]:
        raise CheckError("CHANGELOG.md: ambiguous HTML comment in [Unreleased] link")
    if not reference_has_block_boundary(
        link_index, visible, original, headings, fences
    ):
        raise CheckError(
            "CHANGELOG.md: [Unreleased] link must start a Markdown reference block"
        )
    link = re.fullmatch(
        r" {0,3}\[\s*Unreleased\s*\]:[ \t]*(\S+)[ \t]*", link_text, re.IGNORECASE
    )
    prefix = f"{REPOSITORY}/compare/"
    if (
        not link
        or not link.group(1).startswith(prefix)
        or not link.group(1).endswith("...HEAD")
    ):
        raise CheckError(
            "CHANGELOG.md: invalid [Unreleased] compare link "
            "(expected canonical compare URL ending in ...HEAD)"
        )
    return latest, link.group(1)[len(prefix) : -len("...HEAD")]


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
