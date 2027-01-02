# Use JSONC for configuration files

Use JSONC, which allows comments and trailing commas, as the configuration file format.

Although TOML is easy for people to write,
providing editor autocomplete and validation based on a schema requires additional mechanisms.
In contrast, the ecosystem supports autocomplete and validation for JSONC using JSON Schema,
while JSONC also remains easy for people to write.
This is why JSONC was chosen.

However, tools differ in the JSONC syntax they accept and how they handle trailing commas.
The CLI and web demo therefore use the same configuration parser so that they accept the same syntax
and produce consistent validation results.

Generated default configurations initially omitted `$schema` because the schema itself was still unstable,
not to maintain compatibility with older CLI versions.
Aligned with the policy of not guaranteeing configuration stability before 1.0,
generated defaults now always include `$schema` pointing to the published schema.
This prioritizes out-of-the-box editor autocomplete and validation,
at the trade-off that the published schema tracks `main` and may diverge from an installed CLI.
Users who need a schema matching their installed CLI can generate one locally with `--print-config-schema`.

Under this pre-1.0 policy, the required `"version": 1` field was judged meaningless as a stability signal
and potentially misleading, because it can imply compatibility guarantees that do not exist before 1.0.
It remains required in the current format only to identify the format, not to promise a stable specification.
