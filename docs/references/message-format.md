# Message format reference

`commit-msg-lint` checks a UTF-8 commit message as a header followed by optional body and footer lines.
This reference describes the current implementation, including its footer heuristic;
it is not a general-purpose Conventional Commits or Git trailer parser.
See the [configuration reference](configuration.md) for configuration settings and default types,
and the [Lint rules reference](lint-rules.md) for rule defaults and severity overrides.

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
Independent whitespace and control-character rules still apply.
The header, body, footer, and separators are determined from the remaining logical lines.
The first remaining line is the header, even if it is empty.
Diagnostics retain their one-based line numbers from the original input.
For example, a comment between the header and body does not supply the required blank separator,
and a missing separator is reported on the body's original line.
If all lines are excluded, the result is treated as an empty header: when `header-format` is enabled,
it reports on original line 1 that filtering left the message empty.
If that rule is disabled, it produces no such diagnostic.
Ordinary empty input remains distinct from an input emptied by filtering.

## Header

Before applying any rules, the linter checks the first header against the configured
[ignore patterns](configuration.md#ignored-messages).
A match excludes the entire message silently; the checks below apply only to messages that are not ignored.

A parseable header has this shape:

```text
<type>[(<scope>)][!]: <subject>
```

The brackets denote optional parts, not literal characters.
The parser applies these constraints:

- The type starts with an ASCII letter; subsequent characters may be ASCII letters, digits, or `-`.
- If present, the scope is nonempty and contains no Unicode whitespace or `(`.
  The first `)` closes it.
  The scope can contain Unicode and other non-whitespace characters.
- An optional `!` follows the type or closing `)`.
  The optional marker-style rule can constrain its use with a breaking-change footer.
- The separator is exactly a colon followed by one ASCII space.
  The subject may be empty, but it cannot start with another ASCII space.
  Other characters, including non-ASCII whitespace, are not rejected by the header parser itself.

For a successfully parsed header, the component rules check
that the type is in the configured list using ASCII case-insensitive comparison (`type-enum`),
that it contains no ASCII uppercase letters (`type-case`), that the scope is present if required (`scope-required`),
and that a present scope matches an allowed scope exactly and case-sensitively (`scope-enum`).
They also check that the subject is not empty (`subject-empty`)
and does not end in a literal ASCII period (`subject-full-stop`).
The scope rules are disabled by default; see the configuration reference for how to enable them.

`header-trim` checks the whole header for leading or trailing Unicode whitespace,
and `header-max-width` measures the whole header.
These checks and `control-character` run even when the header cannot be parsed.
If parsing fails, `header-format` is reported when enabled, and none of the component rules run,
even if `header-format` is disabled.
Other lines are still checked.

For example, `FIX:bad.` fails `header-format`; it does not also report `type-case` or `subject-full-stop`.
`feat: ` parses with an empty subject, so it reports both `subject-empty` and `header-trim` under the defaults.
`feat:  change` fails `header-format` because of the second ASCII space.

## Sections and separators

The header is the first logical line.
A header-only message needs no separator.
When body content follows, exactly one blank line must separate it from the header;
missing separators report `section-separator` on the first body line,
while excess blank lines report it on the first excess blank line.
A footer can follow the header directly after one or more blank lines, or follow the body after at least one blank line.
Adjacent recognized footer items need no blank line between them.
If content immediately follows the header,
`section-separator` reports it and breaking-change footer recognition and the marker combination check are skipped.
An unparseable header also suppresses the combination check, but not footer-local checks after a blank line.
Trailing blank lines do not affect recognition of the final content paragraph.

> [!NOTE]
> Due to a current implementation limitation,
> `section-separator` does not report excess blank lines after the header
> when the first nonblank line is a recognized trailer, even if later unconsumed prose is part of the body.

## Footer and trailer detection

Only the last nonblank paragraph after the header is considered for ordinary trailers.
A trailer start is unindented, with ASCII alphanumeric key segments joined by single hyphens, optional spaces or tabs,
and a colon.
Its first value may be empty.
An unindented line beginning with the ASCII case-insensitive prefix `http://` or `https://` is not a trailer start,
even if the URL is incomplete; `https://` is excluded, while `https: value` and `https: //example` are not.
The exact key `BREAKING-CHANGE`, ignoring ASCII case, is reserved and is not an ordinary trailer start or anchor.
It is not subject to ordinary trailer key or value rules.
Immediately following lines beginning with a space, tab or carriage return (Git's `isspace`) continue that trailer.
Other lines are unconsumed prose; scanning resumes after them.
The form `Refs #123` is not an ordinary trailer;
see [Git and Conventional Commits compatibility](#git-and-conventional-commits-compatibility).
A line beginning with `(cherry picked from commit ` is not a trailer, but, as in Git,
it counts as a known start for recognizing a mixed paragraph.
A recognized cherry-pick marker and any continuation lines it owns are exempt from width checks;
independent whitespace and control-character rules still apply.

The paragraph is recognized if all its lines are trailer starts or continuations,
or if at least one start has a known key and starts make up at least 25% of starts plus unconsumed lines.
Continuations do not count toward the threshold.
The built-in known keys are `Signed-off-by`, `Co-authored-by`, `Reviewed-by`, `Acked-by`, `Tested-by`, `Reported-by`,
`Suggested-by`, `Helped-by`, `Approved-by`, `Refs`, and `on-behalf-of`.
`trailer.additional-known-keys`, `trailer.allowed-keys`, and `trailer.required-keys` add project anchors.
Configured policy keys remain anchors even when their corresponding rules are disabled.
Matching is ASCII case-insensitive; recognizing a key does not make it allowed or required by a lint rule.
Conversely, required keys are allowed when an allow-list is configured,
but other known keys are not automatically allowed.
See [Trailer settings](configuration.md#trailer-settings) for policy configuration.

This intentionally recognizes an all-trailer paragraph with unfamiliar keys,
while requiring a known key to keep incidental `Note:` prose from becoming a footer.
The ordinary trailer pass considers the final paragraph before interpreting breaking-change footers;
footer recognition does not change its input or recompute its result.
In an accepted mixed paragraph, unconsumed lines can be body or breaking-change explanation text.
Unconsumed prose immediately before any recognized trailer start
or cherry-pick line causes a `section-separator` diagnostic on that line, even if an earlier trailer was recognized.
Adjacent recognized footer items, general footer values, and breaking-change explanations do not.
In a rejected paragraph, lines may still be recognized by the separate breaking-change footer pass.
Adding an anchor can therefore reclassify a mixed paragraph,
changing body or trailer width diagnostics and exposing separator, trailer format, value, or key diagnostics.
Disabling a policy rule does not remove its configured anchors or reverse that classification.
`trailer-format` checks recognized starts for a colon followed by a space or an empty value; for example,
`Refs:value` and `Refs : value` have invalid separators.
`trailer-empty-value` separately reports a trailer whose start line and continuation lines carry no value.
The optional key rules check only recognized ordinary trailer starts;
a key-shaped line left in the body neither receives key diagnostics nor satisfies a required key.
The required-key rule also checks messages with no recognized trailer block.
An empty-valued recognized trailer counts as present, even if its separator or value is diagnosed separately.
Unknown-key and case violations can both be reported on the same key.
Missing keys are reported at the beginning of the first logical header line,
retaining original input positions when filtering is applied.
Ignored messages bypass these checks.

### Breaking-change footers

Both unindented, exact uppercase tokens `BREAKING CHANGE` and `BREAKING-CHANGE` followed by a colon are recognized
as breaking-change footers, distinct from ordinary trailers.
A footer sequence can start at the beginning of a post-header paragraph, not in the middle of prose.
A general token made of ASCII letters, digits, underscores,
or hyphens with `: ` or ` #` can start the sequence or delimit a subsequent entry; adjacent entries need no blank line.
For example, `Refs #42` can precede a breaking-change footer.
Once recognized, a general footer value continues without indentation, including across blank lines,
until another valid general token, a recognizable breaking-change footer, or an ordinary trailer ownership boundary.
This allows multiline values but can also interpret later prose as part of the value.
Unless another recognized structure owns a line,
general footer tokens and values remain unconsumed prose and use `body-max-width`.
A bare phrase, `BREAKING CHANGE #123`, or a case variant is not a breaking-change marker.
A lowercase hyphenated variant with a valid general separator can still delimit an explanation.

Spaces or tabs immediately before the colon are accepted for recognition only.
A valid separator has no whitespace before the colon and, if text follows on that line,
at least one ASCII space after it.
A colon at the end of the line is also valid, and multiple ASCII spaces before text are allowed.
Thus `BREAKING CHANGE:detail`, `BREAKING-CHANGE : detail`,
and a tab immediately after the colon before text are recognizable but report `trailer-format`.
Independent whitespace and control rules still apply.

The explanation begins after the colon and may continue without indentation, including across blank lines.
It ends at the next valid general footer token and separator, another recognizable breaking-change footer
(including one with a malformed separator),
the first line owned by ordinary trailer recognition, a recognized cherry-pick line, or the end of content.
An invalid general separator such as `Refs:value` ends the explanation only when the ordinary trailer pass claims it.
The explanation is not rewound to the start of that paragraph.
A recognized footer counts as a marker even if its separator or explanation is invalid.
The marker, token, and explanation rules are independent; see the [Lint rules reference](lint-rules.md#built-in-rules).
Acceptance by this linter does not guarantee that a downstream release
or changelog tool interprets a message the same way.

## Git and Conventional Commits compatibility

Git trailers and Conventional Commits footers are related conventions, but their syntax and recognition differ.
This linter applies its own message classification and lint rules; it does not reproduce all of Git's trailer handling.

### Differences from Git

Git's [`interpret-trailers`](https://git-scm.com/docs/git-interpret-trailers) recognizes a trailer block at the end of a
message, or before a `---` line followed by a space or end of line (the patch divider).
The linter only examines the final nonblank paragraph after the header and does not treat `---` as a boundary.
Patch text supplied as part of the input therefore remains subject to body or footer classification and linting.

Git allows Git trailer configuration to affect recognition,
including configured separators and keys used to anchor mixed blocks;
see the [Git configuration manual](https://git-scm.com/docs/git-config).
The linter does not read Git's trailer configuration.
It recognizes colon-separated starts and checks them for `:` or `: `,
and uses its own known-key registry to anchor mixed paragraphs.
The built-in keys and the project recognition
and policy settings are described in [Footer and trailer detection](#footer-and-trailer-detection).
Git permits spaces or tabs between a key and its separator,
while this linter reports such spacing as an invalid trailer separator.
The linter also reports an empty recognized trailer value by default; Git's parser can extract an empty value.

The cherry-pick line `(cherry picked from commit ` is not a difference:
Git also treats it as an anchor without making it a trailer.
A recognized cherry-pick marker and its owned continuation lines are exempt from width checks,
but remain subject to independent whitespace and control-character rules.
Likewise, `Refs #123` is not an ordinary Git trailer by default; its non-recognition is not a difference from Git.

### Conventional Commits footer syntax

[Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/#specification) separately permits a footer
token whose value is separated by either `: ` or ` #`.
Thus `Refs #123` (and forms such as `Key #value`) can be Conventional Commits footers even
though Git does not recognize them as trailers with its default separator.
This linter does not treat the ` #` form as an ordinary trailer.
A general footer token can establish a boundary for breaking-change footer recognition,
but does not by itself change width classification; unconsumed lines remain subject to `body-max-width`.

By contrast, `Refs: #123` uses a colon and can be recognized as an ordinary trailer
when its paragraph meets the linter's recognition heuristic.
The colon form is also accepted by Git's default trailer syntax.

## Whitespace and controls

`line-trailing-whitespace` checks every line after the header for trailing Unicode whitespace,
including whitespace-only lines.
The header uses `header-trim` instead.
A line may produce both a whitespace diagnostic and a control-character diagnostic.

`control-character` checks every line for C0 controls `U+0000`–`U+001F`, DEL and C1 controls `U+007F`–`U+009F`,
bidirectional formatting controls `U+202A`–`U+202E`, and bidirectional isolate controls `U+2066`–`U+2069`.
Tabs and standalone CRs are included.
LF line separators and CRs consumed as part of CRLF are not present in the lines being checked.
The rule reports each forbidden character separately, so a line can have multiple diagnostics.

## Display width and diagnostics

Width rules measure each whole line in display columns using the `unicode-width` 0.2.2 string algorithm with Unicode
17.0.0 data, not bytes, Unicode scalar values, or grapheme counts.
For example, `あ` is two columns.
Ambiguous-width characters use one column by default; configuration can select the CJK calculation instead.
Actual terminal rendering can differ.

By default, header width above 50 columns is a warning and above 72 is an error; body lines,
including breaking-change footer tokens and their explanations, above 72 columns are errors.
Recognized ordinary trailer lines warn above 100 display columns.
A width equal to a limit is allowed.
Each width rule reports at most one diagnostic per line, using the severity of the highest exceeded threshold.
`trailer-max-width` applies to recognized ordinary trailer lines, including continuations;
`body-max-width` applies to unconsumed prose and recognized breaking-change footer lines.
Recognized cherry-pick markers and their owned continuation lines receive no width diagnostics.
Ordinary trailer ownership takes precedence.
See the [Lint rules reference](lint-rules.md) for threshold overrides and the other rule defaults.

Diagnostics are sorted by line number and then rule ID.
By default, enabled non-width rules report errors, except that breaking-change marker and token style,
and configured `trailer-key-enum` and `trailer-key-case`, report warnings.
Warnings do not fail the CLI unless `--strict` is used; errors fail it regardless.
See the [Lint rules reference](lint-rules.md#rule-settings) for enabling, disabling, and changing the severity of rules.

### HTTP(S) identifier width exemption

The shared `display-width.url-exemption` setting controls a narrow exception for body and footer width checks:

- `uri` is the default.
- `iri` accepts IRIs as well.
- `none` disables only this width exception.

The setting does not change trailer detection.
Unindented lines beginning with an ASCII case-insensitive `http://`
or `https://` prefix remain excluded from ordinary trailer starts, even when the width exception is disabled.

The exception applies to each physical line checked by `body-max-width` or `trailer-max-width`.
This includes trailer continuations and breaking-change explanation lines, but never the header.
For shape recognition, only leading and trailing ASCII spaces and tabs are ignored.
A qualifying line contains either an identifier alone or a prefix followed by an identifier.
A prefix is a nonempty token of ASCII alphanumeric segments joined by single hyphens.
It may be surrounded by one matching pair of square brackets.
The prefix is immediately followed by a colon and one or more ASCII spaces.
There can be no whitespace before the colon.
A tab alone after the colon is not a separator.
The prefix need not be an actual trailer or a Markdown reference.
`[1]: <https://example.com/a/long/path>` has the shape even in ordinary prose.
`BREAKING-CHANGE:` has the generic token shape; `BREAKING CHANGE:` is not treated specially.

One matching pair of angle brackets may surround the whole identifier.
No other wrappers are removed.
No Markdown syntax is interpreted.
The entire candidate must parse as a scheme-bearing URI in `uri` mode or IRI in `iri` mode.
It must use the HTTP or HTTPS scheme (ASCII case-insensitive).
It must contain an authority with a nonempty host.
It may contain a fragment.
The parser's URI/IRI syntax governs punctuation and ports.
There is no separate numeric port-range or user-info validation.
Percent escapes are not decoded.

`uri` accepts ASCII URIs, including percent-encoded paths, but not raw Unicode characters in the identifier.
`iri` accepts raw Unicode when valid under IRI syntax.
A valid IRI may absorb adjacent Unicode whitespace or prose as part of the identifier.
There is no separate warning about intent or Unicode whitespace.
Neither mode accepts raw ASCII spaces within an identifier.
Therefore, multiple identifiers or prose separated by ASCII spaces do not match.
The linter does not strip punctuation to guess where an author intended an identifier to end.
Punctuation accepted by the parser remains part of the candidate.

When a line qualifies, its whole-line width diagnostic is suppressed at every threshold, including custom thresholds.
An unusually long prefix or indentation is included in this accepted whole-line exception.
Other diagnostics still examine the original line, including trailing-whitespace and trailer-key checks.
The `none` setting disables this exception without changing rule enablement or existing width exemptions.
It does not undo the independent HTTP(S) trailer-start correction.
