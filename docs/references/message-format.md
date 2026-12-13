# Message format reference

`commit-msg-lint` checks a UTF-8 commit message as a Header followed by optional Body and Footer lines.
This reference describes the current implementation, including its Footer heuristic;
it is not a general-purpose Conventional Commits or Git trailer parser.
See the [configuration reference](configuration.md) for configuration settings and default Types,
and the [Lint Rules reference](lint-rules.md) for Rule defaults and severity overrides.

For example, with the built-in defaults:

```text
feat(parser)!: support multiple inputs

Explain the change and its motivation.

BREAKING CHANGE: callers must provide a list

Refs: issue 123
```

## Input and lines

The CLI reads UTF-8 from standard input or the file specified by `--edit`.
History input asks Git for display-oriented messages in UTF-8; output that remains invalid UTF-8 is an input error.
Git can omit a stored message's NUL and subsequent content; see [history input](cli.md#history-input).
By default, standard input and `--edit` first truncate at the first matching scissors line, then exclude comment lines.
Each operation can be independently disabled.
History input and the public `lint(input, config)` library API and Web demo inspect their input without filtering.
The exact matching conditions, environment controls, Git prefix resolution,
and limitations for standard input and `--edit` are in the [CLI reference](cli.md#message-filtering).
No input file is rewritten.

For linting, every CRLF pair in the remaining input is converted to LF, and at most one final LF is removed.
A standalone CR is not normalized and is checked as a forbidden control character.
Apart from comment and scissors filtering, the CLI performs no trimming, Git cleanup, or Unicode normalization.
In particular, filtering does not add blank lines or remove surviving blank lines as whitespace cleanup.

A **blank line** in the section rules is empty or contains only spaces, tabs and carriage returns (Git's `isspace`).
Independent whitespace and control-character Rules still apply.
Header, Body, Footer, and separators are determined from the remaining logical lines.
The first remaining line is the Header, even if it is empty.
Diagnostics retain their one-based line numbers from the original input.
For example, a comment between the Header and Body does not supply the required blank separator,
and a missing separator is reported on the Body's original line.
If all lines are excluded, the result is treated as an empty Header: when `header-format` is enabled,
it reports on original line 1 that filtering left the message empty.
If that Rule is disabled, it produces no such diagnostic.
Ordinary empty input remains distinct from an input emptied by filtering.

## Header

Before applying any Rules, the linter checks the first Header against the configured
[ignore patterns](configuration.md#ignored-messages).
A match excludes the entire message silently; the checks below apply only to messages that are not ignored.

A parseable Header has this shape:

```text
<type>[(<scope>)][!]: <subject>
```

The brackets denote optional parts, not literal characters.
The parser applies these constraints:

- Type starts with an ASCII letter; subsequent characters may be ASCII letters, digits, or `-`.
- If present, Scope is nonempty and contains no Unicode whitespace or `(`.
  The first `)` closes it.
  Scope can contain Unicode and other non-whitespace characters.
- An optional `!` follows the Type or closing `)`.
  The parser does not otherwise check its meaning or require a `BREAKING CHANGE` Trailer.
- The separator is exactly a colon followed by one ASCII space.
  The Subject may be empty, but it cannot start with another ASCII space.
  Other characters, including non-ASCII whitespace, are not rejected by the Header parser itself.

For a successfully parsed Header, the component Rules check
that the Type is in the configured list using ASCII case-insensitive comparison (`type-enum`),
that it contains no ASCII uppercase letters (`type-case`), that Scope is present if required (`scope-required`),
and that a present Scope matches an allowed Scope exactly and case-sensitively (`scope-enum`).
They also check that Subject is not empty (`subject-empty`)
and does not end in a literal ASCII period (`subject-full-stop`).
The Scope Rules are disabled by default; see the configuration reference for how to enable them.

`header-trim` checks the whole Header for leading or trailing Unicode whitespace,
and `header-max-width` measures the whole Header.
These checks and `control-character` run even when the Header cannot be parsed.
If parsing fails, `header-format` is reported when enabled, and none of the component Rules run,
even if `header-format` is disabled.
Other lines are still checked.

For example, `FIX:bad.` fails `header-format`; it does not also report `type-case` or `subject-full-stop`.
`feat: ` parses with an empty Subject, so it reports both `subject-empty` and `header-trim` under the defaults.
`feat:  change` fails `header-format` because of the second ASCII space.

## Sections and separators

The Header is the first logical line.
A Header-only message needs no separator.
When Body content follows, exactly one blank line must separate it from the Header;
missing separators report `section-separator` on the first Body line,
while excess blank lines report it on the first excess blank line.
A Footer can follow the Header directly after one or more blank lines, or follow the Body after at least one blank line.
Trailing blank lines do not affect recognition of the final content paragraph.

> [!NOTE]
> Due to a current implementation limitation,
> `section-separator` does not report excess blank lines after the Header
> when the first nonblank line is a recognized Trailer, even if later unconsumed prose is Body.

## Footer and Trailer detection

Only the last nonblank paragraph after the Header is considered for ordinary Trailers.
A Trailer start is unindented, with ASCII alphanumeric key segments joined by single hyphens, optional spaces or tabs,
and a colon.
Its first value may be empty.
Immediately following lines beginning with a space, tab or carriage return (Git's `isspace`) continue that Trailer.
Other lines are unconsumed prose; scanning resumes after them.
The form `Refs #123` is not an ordinary Trailer;
see [Git and Conventional Commits compatibility](#git-and-conventional-commits-compatibility).
A line beginning with `(cherry picked from commit ` is not a Trailer, but, as in Git,
it counts as a known start for recognizing a mixed paragraph and is checked only for Footer width.

The paragraph is recognized if all its lines are Trailer starts or continuations,
or if at least one start has a known key and starts make up at least 25% of starts plus unconsumed lines.
Continuations do not count toward the threshold.
The built-in known keys are `Signed-off-by`, `Co-authored-by`, `Reviewed-by`, `Acked-by`, `Tested-by`,
`Reported-by`, `Suggested-by`, `Helped-by`, `Approved-by`, `Refs`, and `on-behalf-of`.
`trailer.additional-known-keys` adds project keys.
Matching is ASCII case-insensitive; recognizing a key does not make it allowed or required by a Lint Rule.
This intentionally recognizes an all-Trailer paragraph with unfamiliar keys,
while requiring a known key to keep incidental `Note:` prose from becoming a Footer.
In an accepted mixed paragraph, unconsumed lines remain Body and only Trailer lines receive Footer width checks.
Prose immediately before the first Trailer causes a `section-separator` diagnostic on that Trailer.
In a rejected paragraph all lines remain Body.
`trailer-format` checks recognized starts for a colon followed by a space or an empty value; for example,
`Refs:value` and `Refs : value` have invalid separators.
`trailer-empty-value` separately reports a Trailer whose start line and continuation lines carry no value.

An unindented, case-sensitive `BREAKING CHANGE` followed by a colon marker at the beginning of a post-Header paragraph
is a breaking-change heading, distinct from ordinary Trailers.
A bare `BREAKING CHANGE` phrase, `BREAKING CHANGE #123` and `BREAKING CHANGELOG:` remain Body text.
The valid separator is a colon followed by one ASCII space;
recognizable departures such as `BREAKING CHANGE:x` report `trailer-format`.
Its explanation can contain unindented lines and internal blank lines; the heading and explanation lines use Body width.
The explanation ends before a blank-separated final paragraph independently recognized as a Trailer block.
Thus `Refs: value` in the same paragraph remains explanation.
`BREAKING-CHANGE` is instead an ordinary Trailer, with ordinary continuation behavior.

## Git and Conventional Commits compatibility

Git trailers and Conventional Commits footers are related conventions, but their syntax and recognition differ.
This linter applies its own message classification and lint Rules; it does not reproduce all of Git's trailer handling.

### Differences from Git

Git's [`interpret-trailers`](https://git-scm.com/docs/git-interpret-trailers) recognizes a trailer block at the end of a
message, or before a `---` line followed by a space or end of line (the patch divider).
The linter only examines the final nonblank paragraph after the Header and does not treat `---` as a boundary.
Patch text supplied as part of the input therefore remains subject to Body or Footer classification and linting.

Git allows Git trailer configuration to affect recognition,
including configured separators and keys used to anchor mixed blocks;
see the [Git configuration manual](https://git-scm.com/docs/git-config).
The linter does not read Git's trailer configuration.
It recognizes colon-separated starts and checks them for `:` or `: `,
and uses its own known-key registry to anchor mixed paragraphs.
The built-in keys and the project setting `trailer.additional-known-keys` are described in
[Footer and Trailer detection](#footer-and-trailer-detection).
Git permits spaces or tabs between a key and its separator,
while this linter reports such spacing as an invalid Trailer separator.
The linter also reports an empty recognized Trailer value by default; Git's parser can extract an empty value.

The cherry-pick line `(cherry picked from commit ` is not a difference:
Git also treats it as an anchor without making it a Trailer.
Here it is checked for Footer width, not ordinary Trailer format or value Rules.
Likewise, `Refs #123` is not a Git ordinary Trailer by default; its non-recognition is not a difference from Git.

### Conventional Commits footer syntax

[Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/#specification) separately permits a footer
token whose value is separated by either `: ` or ` #`.
Thus `Refs #123` (and forms such as `Key #value`) can be Conventional Commits footers even
though Git does not recognize them as trailers with its default separator.
This linter does not treat the ` #` form as an ordinary Trailer: when those lines are unconsumed,
they remain Body text and are linted as Body rather than rejected or prohibited.

By contrast, `Refs: #123` uses a colon and can be recognized as an ordinary Trailer
when its paragraph meets the linter's recognition heuristic.
The colon form is also accepted by Git's default Trailer syntax.

## Whitespace and controls

`line-trailing-whitespace` checks every line after the Header for trailing Unicode whitespace,
including whitespace-only lines.
The Header uses `header-trim` instead.
A line may produce both a whitespace diagnostic and a control-character diagnostic.

`control-character` checks every line for C0 controls `U+0000`–`U+001F`, DEL and C1 controls `U+007F`–`U+009F`,
bidirectional formatting controls `U+202A`–`U+202E`, and bidirectional isolate controls `U+2066`–`U+2069`.
Tabs and standalone CRs are included.
LF line separators and CRs consumed as part of CRLF are not present in the lines being checked.
The Rule reports each forbidden character separately, so a line can have multiple diagnostics.

## Display width and diagnostics

Width Rules measure each whole line in Display Columns using the `unicode-width` 0.2.2 string algorithm with Unicode
17.0.0 data, not bytes, Unicode scalar values, or grapheme counts.
For example, `あ` is two columns.
Ambiguous-width characters use one column by default; configuration can select the CJK calculation instead.
Actual terminal rendering can differ.

By default, Header width above 50 columns is a warning and above 72 is an error;
Body and Footer lines above 72 columns are errors.
A width equal to a limit is allowed.
Each width Rule reports at most one diagnostic per line, using the severity of the highest exceeded threshold.
Footer width applies to recognized ordinary Trailer lines;
Body width applies to unconsumed prose and breaking-change headings and explanations.
See the [Lint Rules reference](lint-rules.md) for threshold overrides and the other Rule defaults.

Diagnostics are sorted by line number and then Rule ID.
By default, enabled non-width Rules report errors.
Warnings do not fail the CLI unless `--strict` is used; errors fail it regardless.
See the [Lint Rules reference](lint-rules.md#rule-settings) for enabling, disabling, and changing the severity of Rules.
