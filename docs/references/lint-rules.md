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
- `thresholds` is supported only by `header-max-width`, `body-max-width`, and `footer-max-width`;
  see [width thresholds](#width-thresholds).

Unspecified rule settings retain their defaults.
Rule configuration is validated even for a disabled rule.
Header component rules (`type-enum`, `type-case`, `scope-required`, `scope-enum`, `subject-empty`,
and `subject-full-stop`) run only when the header can be parsed.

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
`body-max-width` and `footer-max-width` also accept a rule-level `severity`,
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
  one or more blank lines separate a trailer block from preceding content.
  A header-only message needs no separator.

See [Sections and separators](message-format.md#sections-and-separators) for details.

### `body-max-width`

- **Default:** enabled; error above 72 display columns
- **Checks:** Width of each body line in display columns.

See [Width thresholds](#width-thresholds) for configuration.
See [Display width and diagnostics](message-format.md#display-width-and-diagnostics) for measurement.

### `footer-max-width`

- **Default:** enabled; error above 72 display columns
- **Checks:** Width of each footer line in display columns.

See [Width thresholds](#width-thresholds) for configuration.
See [Display width and diagnostics](message-format.md#display-width-and-diagnostics) for measurement.

### `trailer-format`

- **Default:** enabled, error
- **Checks:** Recognized trailer starts and breaking-change headings use the expected colon separator.

See [Footer and trailer detection](message-format.md#footer-and-trailer-detection) for details.

### `trailer-empty-value`

- **Default:** enabled, error
- **Checks:** Each recognized trailer has a value.
  A value on the start line or any continuation line is enough.

Unconsumed prose and `BREAKING CHANGE` headings are not checked.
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

These key rules do not check `BREAKING CHANGE` headings, cherry-pick markers, or unrecognized body text.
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
