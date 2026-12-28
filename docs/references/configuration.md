# Configuration reference

`commit-msg-lint` uses JSONC to override its built-in configuration.
Unspecified settings retain their built-in defaults; a configuration file does not replace the entire profile.
The CLI and Web demo use the same configuration format; an empty configuration in the Web demo uses the defaults.

## Generating a configuration file

At the Git repository root, generate an editable configuration from the built-in defaults:

```sh
commit-msg-lint --print-default-config > commit-msg-lint.jsonc
```

Shell redirection overwrites an existing `commit-msg-lint.jsonc`.
The output is editable, pretty-printed JSON without comments or trailing commas.
It includes `$schema` metadata pointing to the latest public schema.
The Web demo's generated default configuration includes the same metadata.
Customize the generated file as needed.

## Editor schema and compatibility

The optional `$schema` key associates a configuration with an editor schema.
It must be a non-null string; the CLI and Web demo ignore it and do not fetch its URL.
Existing configurations without it remain valid.
The generated defaults point to:

<https://sgryjp.github.io/commit-msg-lint/commit-msg-lint.schema.json>

This Draft-07 schema tracks `main`, not a particular CLI release, and may not match an installed CLI.
To generate a schema matching the installed CLI instead, use the standalone command:

```sh
commit-msg-lint --print-config-schema > commit-msg-lint.schema.json
```

Shell redirection overwrites the destination.
Associate the generated schema with the configuration in your editor to use it instead of the public schema.
The CLI is pre-1.0.0 and its configuration schema may change.
The required `"version": 1` identifies the current format; it does not promise a stable specification.

The schema includes VS Code's `allowTrailingCommas: true` annotation to avoid trailing-comma warnings
when editing JSONC.
It is a VS Code extension, not a standard JSON Schema validation keyword; other tools may ignore it.
Schema validators may require JSON rather than JSONC.
Schema validation also cannot catch every configuration error,
such as duplicate keys or threshold limits and severities that are not in the required order.
The configuration parser remains authoritative for JSONC grammar and all configuration rules.
Schema `default` annotations are informational and do not apply defaults;
the parser applies the built-in defaults for omitted settings.

## Finding a configuration file

Use `--config <path>` to select a file explicitly.
The path is relative to the current working directory unless it is absolute.
An explicit path is used instead of automatic discovery and must refer to a readable UTF-8 file.
Its contents are parsed as JSONC regardless of the file extension.

Without `--config`, the CLI uses Git to find the root of the repository containing the current working directory
and looks only for `commit-msg-lint.jsonc` at that root.
Files in subdirectories are not searched.
If the file is absent or the current directory is outside a Git repository, the built-in defaults are used.
Other discovery failures, including failure to run Git, are errors.

JSONC accepts JSON with `//` line comments, `/* ... */` block comments, and trailing commas in objects and arrays.
JSON5 extensions such as unquoted keys and single-quoted strings are not supported.
Unknown or duplicate object keys, including rule IDs, and explicit `null` values are rejected;
omit optional fields to retain their defaults instead.
Invalid JSONC, an unreadable file, and invalid values or combinations are configuration errors.
They do not fall back to defaults.
Configuration errors exit with code `2`.

The [CLI's comment and scissors filtering controls](cli.md#message-filtering) are independent per-invocation environment
variables, not settings in the shared JSONC configuration.
Explicit `--config` bypasses configuration discovery, not necessarily the separate Git lookup for the comment prefix.

## Example

```jsonc
{
  "$schema": "https://sgryjp.github.io/commit-msg-lint/commit-msg-lint.schema.json",
  "version": 1,
  "conventional": {
    "types": ["feat", "fix", "docs", "refactor", "test"],
    "scope-required": true,
    "allowed-scopes": ["cli", "parser", "docs"],
  },
  "display-width": {
    "ambiguous-width": 2,
    "url-exemption": "iri",
  },
  "trailer": {
    "additional-known-keys": ["Project-ID"],
    "allowed-keys": ["Reviewed-by", "Refs"],
    "required-keys": ["Signed-off-by"],
    "key-case": "sentence-kebab-case",
  },
  "rules": {
    // Warn at 51 columns and error at 73 columns.
    "header-max-width": {
      "thresholds": [
        { "limit": 50, "severity": "warning" },
        { "limit": 72, "severity": "error" },
      ],
    },
    "subject-full-stop": {
      "enabled": false,
    },
    "trailer-key-enum": {
      "severity": "error",
    },
  },
}
```

In this example, `Project-ID` is a recognition anchor but is not permitted by the key policy.
The only required key is the top-level integer `version`, which must be `1`.
All other objects and keys are optional.
The minimal configuration file is:

```json
{ "version": 1 }
```

## Trailer settings

The optional `trailer` object contains:

- `additional-known-keys`: An array of extra recognition anchors, empty by default.
  The former name `trailer.known-keys` is not accepted; rename it to `trailer.additional-known-keys`.
- `allowed-keys`: An array of permitted keys.
  If omitted, recognized keys are unrestricted.
  If specified, it enables `trailer-key-enum`: only keys in this array or `required-keys` are permitted.
  An empty array permits only required keys.
- `required-keys`: An array of keys required in each non-ignored message.
  If omitted or empty, no keys are required.
  Specifying it enables `trailer-key-required`.
  Required keys are also permitted when `allowed-keys` is specified, even if `trailer-key-required` is disabled.
  Without `allowed-keys`, required keys do not restrict other keys.
- `key-case`: A case pattern for all recognized ordinary trailer keys.
  If omitted, case is unrestricted.
  Specifying it enables `trailer-key-case`.
  The available patterns are:
  - `sentence-kebab-case`: the first ASCII letter in the key is uppercase and the rest are lowercase,
    such as `Signed-off-by`.
  - `kebab-case`: all ASCII letters are lowercase, such as `signed-off-by`.
  - `pascal-kebab-case`: the first ASCII letter in each hyphen-separated segment is uppercase
    and the rest are lowercase, such as `Signed-Off-By`.

Digits do not affect case or prevent a later letter from being first: `2Foo-3Bar` satisfies `pascal-kebab-case`.
A key without letters satisfies every pattern.
Key membership and requiredness use ASCII case-insensitive comparison independently of the case pattern.
Each configured key must consist of nonempty ASCII alphanumeric segments joined by single hyphens.
Duplicate keys, including ASCII case variants, are treated as one;
missing-key diagnostics use the first configured spelling.
Invalid keys are configuration errors even if their corresponding rule is disabled.
The reserved key `BREAKING-CHANGE` is rejected in all three key arrays, ignoring ASCII case.
Remove it from existing trailer settings: breaking-change footers are checked separately.
`require-footer` can require a footer on marked breaking changes, but does not require one on every commit.

Each policy setting enables its corresponding rule unless an explicit `rules` override disables it.
Explicitly enabling a policy rule without its setting is a configuration error; an empty array counts as specified.
Use rule-level `enabled` and `severity` overrides to control diagnostics;
see the [Lint rules reference](lint-rules.md#built-in-rules) for defaults.

Keys in `allowed-keys` and `required-keys` also anchor mixed trailer block recognition,
even when their policy rules are disabled.
Built-in and `additional-known-keys` anchors do not automatically permit or require a key;
recognition and policy remain distinct.
Git configuration does not alter these anchors.
Adding an anchor can change which lines are classified as trailers and thus affect other diagnostics.
See [Footer and trailer detection](message-format.md#footer-and-trailer-detection) for the threshold and consequences.

## Ignored messages

The optional `ignore` object controls which messages bypass **all** lint rules.
By default, `merge`, `revert`, and `autosquash` are each `true`, and `header-patterns` is an empty array.
Each group can be disabled independently.
Custom patterns are additive, even when every built-in pattern is disabled:

```jsonc
{
  "version": 1,
  "ignore": {
    "merge": false,
    "revert": false,
    "autosquash": false,
    "header-patterns": ["^Release: ", "社内専用"],
  },
}
```

Built-in patterns are case-sensitive, use literal ASCII spaces, and match the beginning of the first header.
They do not require the rest of the header to end at the pattern boundary.
In the following list, `.*` means zero or more characters:

- `autosquash`: `^fixup! `, `^amend! `, `^squash! `.
- `merge`: `^Merge branch `, `^Merge tag `, `^Merge remote-tracking branch `, `^Merge pull request `,
  `^Merge .* into .*`, `^Merged .* (in|into) .*`, `^Merged PR .*: .*`, `^Automatic merge`,
  and `^Auto-merged .* into .*`.
- `revert`: `^(Revert|Reapply|revert|reapply) `.

An autosquash target can be empty or contain another prefix.
It need not follow the Conventional Commits specification.
The separating space is required: `fixup!invalid` is not ignored.
`revert: ...` is a Conventional Commit header, not a built-in revert match.
A merge-like body line alone does not cause an ignore.

`header-patterns` is an array of nonempty strings using `regex-lite` syntax.
Each pattern searches only the first header and may match a substring; use `^` and `$` to anchor it.
Unicode literals are supported, but Unicode character classes are not: `\w`, `\s`, and `\d` use ASCII definitions.
Look-around and backreferences are unsupported.
Empty or invalid patterns are configuration errors, even if another ignore matches;
a valid pattern such as `.*` may match every header.
The editor schema cannot validate all regex syntax; configuration parsing remains authoritative.

Matching is based on text, not provenance: manually written messages can match,
and Git or hosting service messages may not.
In particular, GitLab custom merge templates cannot all be recognized from text alone; configure a pattern if needed.
No autosquash target or `amend!` replacement message is validated.
A match silently excludes the entire message, including body, footer, width, and control characters:
no warnings or errors are produced, even with `--strict`.
This trades universal width and severity enforcement for usable generated-message workflows.
Nonmatching messages retain all configured rules and severities.
The CLI applies this policy after its usual filtering for standard input and `--edit`;
history input applies it to Git's message output without editor filtering.
The library and Web demo apply it to their unfiltered input.

## Conventional Commit settings

The optional `conventional` object contains:

- `types`: An array of strings that replaces the default list of allowed types.
  The default is `["build", "chore", "ci", "docs", "feat", "fix", "perf", "refactor", "revert", "style", "test"]`.
  The `type-enum` rule compares types using ASCII case-insensitive matching.
  The separate `type-case` rule enforces lowercase.
  An empty array is invalid while `type-enum` is enabled.
- `scope-required`: A boolean, defaulting to `false`.
  When `true`, it enables the `scope-required` rule.
- `allowed-scopes`: An array of strings.
  By default it is unspecified and scopes are unrestricted.
  Setting it enables the `scope-enum` rule, which compares scopes exactly and case-sensitively.
  An empty array permits no scope.
  `"scope-required": true` cannot be combined with an empty `allowed-scopes` array,
  even if a rule override disables either rule.

Rule-level `enabled` settings are applied after these settings,
so they can override the rule states implied by `scope-required` and `allowed-scopes`.
Enabling `scope-enum` explicitly requires `allowed-scopes` to be specified, including when the array is empty.

## Display width settings

The optional `display-width` object contains:

- `ambiguous-width`: Either `1` (the default) or `2`.
  This selects the normal or CJK width calculation, respectively, for characters with ambiguous display width.
- `url-exemption`: Controls which HTTP(S) identifiers bypass body and footer width checks.
  - `uri`: The default; accepts complete ASCII URIs.
  - `iri`: Also accepts syntactically valid Unicode IRIs.
  - `none`: Disables only the width exception; it does not disable either width rule.
  - `none` does not restore recognition of unindented HTTP(S) starts as ordinary trailer starts.
  - The exception never applies to header width, and other diagnostics inspect the original lines.
  - See [HTTP(S) identifier width exemption](message-format.md#https-identifier-width-exemption) for the line shape
    and parser behavior.

Width rules measure display columns rather than bytes or characters.
The implementation uses `unicode-width` 0.2.2 with Unicode 17.0.0 data.

## Rule settings

The optional `rules` object overrides individual built-in rules.
The breaking-change rules accept independent marker and token preferences:

```jsonc
{
  "version": 1,
  "rules": {
    "breaking-change-marker-style": { "policy": "require-both" },
    "breaking-change-token-style": { "style": "hyphen-only" },
    "breaking-change-empty-explanation": { "severity": "warning" },
  },
}
```

Marker `policy` is `any` (default), `require-bang`, `require-footer`, `require-both`, or `footer-only`.
Token `style` is `any` (default), `space-only`, or `hyphen-only`.
Each rule also supports `enabled` and `severity`; disabling one does not change footer recognition or other rules.
Settings are validated even when a rule is disabled.
Unknown properties and enum values are errors.
See the [Lint rules reference](lint-rules.md) for rule defaults, severity overrides, and width thresholds.
For message structure and detailed rule behavior, see the [message format reference](message-format.md).
