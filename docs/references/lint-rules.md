# Lint rules reference

Lint rules check commit messages against the built-in policy.
Use the `rules` object in the [configuration](configuration.md) to override individual rules.
For message structure and detailed rule behavior, see the [message format reference](message-format.md).
For CLI options and diagnostics, see the [CLI reference](cli.md).

## Rule settings

Use an object named for the rule ID inside `rules` to override a built-in rule:

```jsonc
{
  "version": 1,
  "rules": {
    "type-case": { "enabled": true, "severity": "warning" },
  },
}
```

- `enabled` is a boolean.
  A disabled rule produces no diagnostics.
- `severity` is either `"warning"` or `"error"`.
  Warnings normally leave the exit code at `0`; errors result in exit code `1`.
  With `--strict`, warnings also result in exit code `1` without changing their reported severity.
- `thresholds` is supported only by `header-max-width`, `body-max-width`, and `trailer-max-width`;
  see [width thresholds](#width-thresholds).

Unspecified rule settings retain their defaults.
Rule configuration is validated even for a disabled rule.
Header component rules (`type-enum`, `type-case`, `scope-required`, `scope-enum`, `subject-empty`,
and `subject-full-stop`) run only when the header can be parsed.
The marker combination check also requires a parseable header and a blank line before any following content.

## Width thresholds

A width rule's `thresholds` array replaces its default thresholds.
Each entry must have an integer `limit` and a `severity`:

```jsonc
{
  "version": 1,
  "rules": {
    "body-max-width": {
      "thresholds": [
        { "limit": 60, "severity": "warning" },
        { "limit": 80, "severity": "error" },
      ],
    },
  },
}
```

Limits are non-negative and must be in strictly increasing order.
The array must not be empty.
Severities must stay the same or increase from `warning` to `error` as limits increase.
A line violates a threshold only when its width is greater than its limit.
When multiple thresholds are exceeded,
the rule reports one diagnostic using the severity of the highest exceeded threshold.

`header-max-width` must use `thresholds` to change severity; it does not accept a rule-level `severity`.
`body-max-width` and `trailer-max-width` also accept a rule-level `severity`,
which changes the severity of their default thresholds.
A rule object cannot specify both `severity` and `thresholds`.
Other rules do not accept `thresholds`.

## Built-in rules

All rules are enabled with `error` severity by default, except as noted below.

### `header-format`

- **Default:** enabled, error
- **Checks:** Header syntax: type, optional scope and `!`, and the `: ` separator.

See [Header](message-format.md#header) for the parsing rules.

### `type-enum`

- **Default:** enabled, error
- **Checks:** The type is in the allowed `types` list, ignoring ASCII case.

### `type-case`

- **Default:** enabled, error
- **Checks:** The type contains no uppercase ASCII letters.

### `scope-required`

- **Default:** disabled
- **Checks:** A scope is present.

### `scope-enum`

- **Default:** disabled
- **Checks:** A present scope matches an entry in `allowed-scopes`.

### `subject-empty`

- **Default:** enabled, error
- **Checks:** The subject is not empty.

### `header-trim`

- **Default:** enabled, error
- **Checks:** The header has no leading or trailing whitespace.

### `subject-full-stop`

- **Default:** enabled, error
- **Checks:** The subject does not end in `.`.

### `header-max-width`

- **Default:** enabled; warning above 50, error above 72 display columns
- **Checks:** Header width in display columns.

See [Width thresholds](#width-thresholds) for configuration.
See [Display width and diagnostics](message-format.md#display-width-and-diagnostics) for measurement.

### `section-separator`

- **Default:** enabled, error
- **Checks:** Exactly one blank line separates the header and body;
  one or more blank lines separate a footer section from the header or body.
  Adjacent footer items need no blank line.
  A header-only message needs no separator.

See [Sections and separators](message-format.md#sections-and-separators) for details.

### `body-max-width`

- **Default:** enabled; error above 72 display columns
- **Checks:** Width of each body line in display columns,
  including recognized breaking-change footer tokens and their explanation lines.
  Qualifying HTTP(S) URI or IRI-only lines are exempt according to `display-width.url-exemption`.

See [Width thresholds](#width-thresholds) for configuration.
See [Display width and diagnostics](message-format.md#display-width-and-diagnostics) for measurement.

### `trailer-max-width`

- **Default:** enabled; warning above 100 display columns
- **Checks:** Width of each physical line owned by a recognized ordinary trailer, including its continuation lines.
  Qualifying HTTP(S) URI or IRI-only lines are exempt according to `display-width.url-exemption`.

Breaking-change footer tokens and their explanation lines use `body-max-width` instead.
Recognized cherry-pick markers and their owned continuation lines are exempt from width checks.

See [Width thresholds](#width-thresholds) for configuration.
See [Display width and diagnostics](message-format.md#display-width-and-diagnostics) for measurement.

### `breaking-change-marker-style`

- **Default:** enabled, warning; `policy: "any"`
- **Checks:** The combination of header `!` and breaking-change footer follows the selected policy.

| Policy | Neither | `!` only | Footer only | Both |
| --- | --- | --- | --- | --- |
| `any` | Pass | Pass | Pass | Pass |
| `require-bang` | Pass | Pass | Violation | Pass |
| `require-footer` | Pass | Violation | Pass | Pass |
| `require-both` | Pass | Violation | Violation | Pass |
| `footer-only` | Pass | Violation | Pass | Violation |

Unmarked messages pass: this rule does not infer breaking changes.
Recognized footers count even with an empty explanation, malformed separator, or disallowed spelling.
At most one diagnostic is reported per message: a missing `!` at the header colon, a forbidden `!` at that character,
or a missing footer at the start of the header.

### `breaking-change-token-style`

- **Default:** enabled, warning; `style: "any"`
- **Checks:** Each recognized breaking-change footer uses the selected spelling: `space-only` permits `BREAKING CHANGE`,
  `hyphen-only` permits `BREAKING-CHANGE`, and `any` permits both.

### `breaking-change-empty-explanation`

- **Default:** enabled, error
- **Checks:** Each recognized breaking-change footer has at least one non-whitespace Unicode character in its
  explanation.
  An explanation may begin on a later line.

This rule does not require a footer when only `!` is present.
Disabling it does not enable `trailer-empty-value` for breaking-change footers.
Token and explanation diagnostics are independent and reported at most once per footer.
See [Footer and trailer detection](message-format.md#footer-and-trailer-detection) for recognition and boundaries.

### `trailer-format`

- **Default:** enabled, error
- **Checks:** Recognized ordinary trailer starts
  and both breaking-change footer spellings use the expected colon separator.

See [Footer and trailer detection](message-format.md#footer-and-trailer-detection) for details.

### `trailer-empty-value`

- **Default:** enabled, error
- **Checks:** Each recognized trailer has a value.
  A value on the start line or any continuation line is enough.

Unconsumed prose and breaking-change footers are not checked.
See [Footer and trailer detection](message-format.md#footer-and-trailer-detection) for details.

### `trailer-key-enum`

- **Default:** disabled; warning when `trailer.allowed-keys` is specified
- **Checks:** Each recognized ordinary trailer key is in the ASCII case-insensitive union of `allowed-keys`
  and `required-keys`.

Reports each disallowed occurrence on its key.
Known recognition keys are not automatically allowed.
Omitting `allowed-keys` leaves keys unrestricted; an empty list permits only required keys.

### `trailer-key-required`

- **Default:** disabled; error when `trailer.required-keys` is specified
- **Checks:** Each distinct required key appears in a recognized ordinary trailer, ignoring ASCII case.

Reports each missing key separately at the beginning of the first logical header line, with a zero-length range.
An empty value still counts as present; `trailer-empty-value` checks it independently.
A key-shaped line left as body text does not satisfy this rule.

### `trailer-key-case`

- **Default:** disabled; warning when `trailer.key-case` is specified
- **Checks:** Each recognized ordinary trailer key follows the configured case pattern.

Reports each violation on its key.
A key can violate both this rule and `trailer-key-enum`; separator and value checks also run independently.

These key rules do not check either breaking-change footer spelling, cherry-pick markers, or unrecognized body text.
Ignored messages bypass them, including the required-key check.
For settings, activation, overrides, and patterns, see [Trailer settings](configuration.md#trailer-settings).

### `line-trailing-whitespace`

- **Default:** enabled, error
- **Checks:** Body and footer lines have no trailing whitespace.

See [Whitespace and controls](message-format.md#whitespace-and-controls) for details.

### `control-character`

- **Default:** enabled, error
- **Checks:** Lines contain no forbidden control or bidirectional characters.

See [Whitespace and controls](message-format.md#whitespace-and-controls) for details.
