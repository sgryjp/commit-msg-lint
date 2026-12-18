# Configuration schema

## Purpose and boundary

The configuration schema supports editor completion and validation for JSONC configuration files.
It uses JSON Schema Draft-07 and includes the `allowTrailingCommas` editor annotation.
The configuration parser remains authoritative: schema validation does not replace JSONC parsing or semantic validation.

## Generation and distribution

The running CLI generates a deterministic, pretty-printed schema for its configuration version.
Rule IDs, descriptions, and common override properties are generated from shared rule metadata.
Rule-specific style settings and other configuration properties
and constraints are expressed explicitly in the schema generator.

The `--print-config-schema` command prints the schema for the running CLI.
The published schema tracks `main` and may differ from the schema for an installed release.
The generated schema and the checked-in published schema must remain synchronized.

## Relationship to configuration validation

The schema describes structural constraints, including known properties, value types, rule-specific overrides,
and cross-field conditions expressible in Draft-07.
Optional values that the parser rejects when explicitly set to `null` must not be described as nullable.
Descriptions and defaults provide editor guidance; they do not change how the parser applies defaults or overrides.

The optional `trailer.additional-known-keys` array defaults to empty and adds keys to the built-in recognition anchors.
Each key consists of ASCII alphanumeric segments joined by single hyphens; matching is ASCII case-insensitive.
The schema and parser both validate this shape and reject the reserved `BREAKING-CHANGE` key, regardless of ASCII case.
These keys help recognize mixed trailer blocks, rather than defining allowed or required keys.

The optional `trailer.allowed-keys` and `trailer.required-keys` arrays use the same key grammar.
Together with `trailer.key-case`, these settings activate their corresponding rules unless explicitly disabled;
the schema and parser reject explicitly enabled rules without their settings.
The configured policy keys also anchor mixed trailer block recognition, even when their rules are disabled.
An omitted allowed list imposes no restriction; an empty list permits only required keys.

The breaking-change marker and token style rules have rule-specific `policy` and `style` enums.
Both are enabled with warning severity and default to `any`.
The breaking-change empty-explanation rule is enabled with error severity by default.
The schema and parser validate these settings even when a rule is disabled.

The `trailer-empty-value` rule is enabled with error severity by default.
Like other non-width rules, its schema permits `enabled` and `severity` overrides but not `thresholds`.
It reports recognized trailers with no value on either the start line or a continuation line;
`trailer-format` separately checks recognized separators.

Some constraints remain outside the schema.
The parser checks JSONC syntax and duplicate keys, regex-lite pattern syntax,
and the ordering of threshold limits and severities.
A document can therefore pass schema validation and still be rejected by the parser.
Schema and parser behavior are compared in tests,
but agreement on tested examples does not guarantee identical behavior for all inputs.

## Generation approach and trade-offs

The schema is assembled explicitly rather than generated from the serialized configuration types.
Deriving a schema from those types would reduce some duplication of field names and types,
but it would still require customization for rule-specific properties, cross-field conditions,
and optional non-null values.
Explicit assembly keeps these editor-facing constraints visible and preserves control over the Draft-07 output,
at the cost of maintaining some structure and defaults separately from the parser.

Shared rule metadata and schema/parser agreement tests reduce, but do not eliminate, the risk of drift.
If the configuration surface grows enough that duplicated structure becomes the dominant maintenance cost,
reconsider generating part of the schema from the input types.
Any alternative must preserve the editor-facing constraints, descriptions, Draft-07 compatibility,
and the parser's authoritative role.

The generation approach does not change the design principles for measuring display columns
or separating warnings from errors.
The schema must continue to describe the corresponding settings and severity choices accurately.

## Change and verification policy

When configuration behavior changes, update the schema's properties, constraints, descriptions,
and defaults as applicable.
Verify representative accepted and rejected inputs against both the schema and the parser,
and test parser-only constraints separately.
Check that the schema is valid Draft-07, generation is deterministic,
and the published copy matches the generated output.

## Related files

- [Configuration parser, defaults, and rule metadata](../../src/config.rs)
- [Schema generator](../../src/schema.rs)
- [Schema and parser agreement tests](../../tests/schema.rs)
- [Published schema](../../site/commit-msg-lint.schema.json)
- [Configuration reference](../references/configuration.md)
- [Lint rules reference](../references/lint-rules.md)
- [JSONC configuration decision](../adr/0003-jsonc-configuration.md)
- [Design principles](../design-principles.md)
