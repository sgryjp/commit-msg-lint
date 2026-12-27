# Commit message filtering

## Purpose and context

The commit-msg-lint CLI filters commit message input to reduce false rejections caused by editor comments and diffs,
including in verbose commits.
Git's `commit-msg` hook receives the message before cleanup,
and its arguments alone do not reveal the effective cleanup or verbose setting.
The CLI therefore cannot reliably reproduce Git's final message.

The decision record explains the default filtering policy and its trade-offs.
The CLI reference describes current behavior and controls, and the Git input research covers the underlying behavior.

## Scope and trade-offs

The CLI enables comment removal and scissors truncation by default for standard input and `--edit`.
The two operations can be disabled independently per commit through environment variables,
without changing shared configuration or requiring a dedicated hook mode.
The CLI does not infer a mode from the input path or `GIT_EDITOR` and does not modify the input file.

The CLI's filtering approximates Git's own cleanup process.
For example, Git normally retains comments supplied with `-m` or `-F`,
and ordinary non-verbose `strip` cleanup can remove a scissors-shaped comment while retaining the lines after it.
The CLI's defaults instead remove comments and truncate at scissors.
Consequently, content that Git actually retains can be excluded from linting.
Conversely, the linter can report whitespace that Git would later clean up.
Callers must align their linting policy with the intended Git behavior.

History input, the public library interface, and the Web demo check their input without this filtering.
History input uses Git's display-oriented message output and has its own limitations.
Hook installation and paths where hooks do not run are outside this design.

Filtering does not change footer heuristics, trailer rules, or special header exemptions.
It also preserves the design principles of measuring display width and distinguishing warnings from errors;
it does not change the meaning of `--strict`.

## Filtering and line structure

Filtering is independent of Git invocation and runs before normalization, parsing, and linting:

1. If enabled, truncate at the first scissors line.
2. If enabled, remove comment lines from the remainder.
3. Pass the remaining logical lines to normalization, parsing, and linting.

Scissors truncation precedes comment removal so the marker is not removed before its cut position is found.
The operations are independent: when only comment removal is enabled,
a scissors-shaped comment is removed without truncating subsequent lines.

Scissors recognition uses the original line ending and requires an exact match ending in LF.
This fixed condition does not automatically track every Git version.
With `Git 2.54.0 (Apple Git-157)` on macOS, `git commit -e --cleanup=scissors` cut at an LF marker saved by the editor,
but not at a CRLF marker; in the latter case, subsequent cleanup converted the remaining line endings to LF.
Windows-specific behavior and real-hook tests with Git for Windows have not been verified.
C runtime text-mode conversion alone is not enough to determine how Git reads the input.
The LF-only condition can be reconsidered if an actual problem is confirmed.
Exact matching conditions are in the CLI reference.

Logical lines retain their original 1-based line numbers after filtering.
Structural checks use the remaining lines without skipping or inventing blank lines,
while diagnostics refer to original positions.
If filtering removes every line, the result is treated as an empty header and, when `header-format` is enabled,
reported on original line 1 with an explanation.
Ordinary empty input remains distinct.
Normalization and the treatment of whitespace and control characters are otherwise unchanged.

The first remaining logical line is the header.
A header-only message needs no separator; when body content follows,
exactly one blank line is required between it and the header.
A recognized footer can follow the header or body after at least one blank line.
Only the last nonblank paragraph after the header is considered for ordinary trailer recognition;
unconsumed prose remains part of the body,
and a missing separator before an independently recognized trailer after body prose is diagnosed.
Breaking-change footers are recognized separately after ordinary trailers.
Their token and explanation lines use `body-max-width`, which errors above 72 display columns by default;
recognized ordinary trailer lines use `trailer-max-width`, which warns above 100 display columns by default.
Qualifying HTTP(S) identifier lines are exempt from both rules by default;
`display-width.url-exemption` controls this exception;
see the [message format reference](../references/message-format.md#https-identifier-width-exemption).
Recognized cherry-pick markers and their owned continuation lines are exempt from width checks.
Adjacent items in a footer section do not require a blank line.

> [!NOTE]
> Due to a current implementation limitation,
> `section-separator` does not report excess blank lines after the header
> when the first nonblank line is a recognized trailer, even if later unconsumed prose is part of the body.

For section boundaries, a blank line is empty or contains only ASCII spaces, tabs, or carriage returns.
A nonblank line beginning with one of those characters continues a preceding trailer start or continuation;
the cherry-pick recognition anchor also accepts continuations.
LF separates logical lines, and CRLF is normalized to LF;
other Unicode whitespace is not a blank-line or continuation marker.
Independent whitespace and control-character rules still apply, including to tabs and standalone CRs.
See the message format reference for recognition conditions and boundary diagnostics.

## Git and prefix resolution

When either filtering operation is enabled,
the CLI resolves the comment prefix using Git in the inherited repository context
and passes it to the Git-independent filtering logic.
Git determines repository membership and resolves configuration, including aliases and includes;
the CLI does not infer the prefix from the input path or guess a prefix for `auto`.
If both operations are disabled, prefix resolution does not invoke Git,
although configuration discovery may still do so.

This separation keeps preprocessing, parsing,
and linting independent of Git and allows unfiltered callers to avoid prefix resolution.
The CLI reference describes prefix lookup, errors, compatibility limits, and environment-dependent behavior.
Prefix overrides for Git-independent preprocessing or stable agent execution remain a future consideration.

## Related files

- [CLI filtering policy and Git prefix resolution](../../src/cli_policy.rs)
- [Filtering, parsing, and linting](../../src/lint.rs)
- [Trailer recognition](../../src/lint/trailer.rs)
- [CLI integration](../../src/main.rs)
- [CLI tests](../../tests/cli.rs)
- [Git hook tests](../../tests/git_hook.rs)
- [CLI reference: message filtering](../references/cli.md#message-filtering)
- [CLI reference: history input](../references/cli.md#history-input)
- [Message format reference](../references/message-format.md#input-and-lines)
- [Default message filtering decision](../adr/0002-default-message-filtering.md)
- [Git commit message input research](../research/2026-11-13-git-commit-message-input.md)
- [Design principles](../design-principles.md)
- [Future considerations](../../TODO.md)
