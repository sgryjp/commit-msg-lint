//! Generation of the configuration schema for the running version.

use serde_json::{Map, json};

use crate::config::{
    Config, RULE_METADATA, RuleKind, TRAILER_POLICY_METADATA, default_rule_severity,
};

/// Returns a deterministic, pretty-printed Draft-07 configuration schema.
pub fn config_schema_json() -> Result<String, serde_json::Error> {
    let mut rules = Map::new();
    for metadata in RULE_METADATA {
        let mut properties = Map::new();
        let mut enabled = json!({
            "type": "boolean",
            "description": "A disabled Rule produces no diagnostics."
        });
        if !matches!(metadata.kind, RuleKind::Scope | RuleKind::TrailerPolicy) {
            enabled["default"] = json!(true);
        }
        properties.insert("enabled".into(), enabled);
        if metadata.kind.supports_severity() {
            let default_severity = default_rule_severity(metadata.id);
            properties.insert(
                "severity".into(),
                json!({
                    "type": "string", "enum": ["warning", "error"],
                    "default": default_severity.to_string(),
                    "description": "Diagnostic severity. For line-width rules, changes the severity of default thresholds."
                }),
            );
        }
        if metadata.kind.supports_thresholds() {
            properties.insert(
                "thresholds".into(),
                json!({
                    "type": "array", "minItems": 1,
                    "items": {"$ref": "#/definitions/threshold"},
                    "description": "Replaces default thresholds. Limits must increase strictly; severity must stay the same or increase from warning to error."
                }),
            );
        }
        match metadata.id {
            "breaking-change-marker-style" => {
                properties.insert("policy".into(), json!({
                    "type": "string", "enum": ["any", "require-bang", "require-footer", "require-both", "footer-only"],
                    "default": "any", "description": "Required combination of breaking-change markers."
                }));
            }
            "breaking-change-token-style" => {
                properties.insert("style".into(), json!({
                    "type": "string", "enum": ["any", "space-only", "hyphen-only"],
                    "default": "any", "description": "Permitted breaking-change footer token spelling."
                }));
            }
            _ => {}
        }
        let mut rule = json!({
            "type": "object", "description": metadata.description,
            "properties": properties, "additionalProperties": false
        });
        if metadata.kind.supports_severity() && metadata.kind.supports_thresholds() {
            rule["not"] = json!({"required": ["severity", "thresholds"]});
        }
        rules.insert(metadata.id.into(), rule);
    }

    let mut schema = json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "commit-msg-lint configuration",
        "description": "JSONC configuration overrides built-in defaults. The parser also validates JSONC syntax, duplicate keys, and threshold ordering.",
        "allowTrailingCommas": true,
        "type": "object",
        "required": ["version"],
        "additionalProperties": false,
        "properties": {
            "$schema": {
                "type": "string",
                "description": "Optional editor schema association; ignored by the parser."
            },
            "version": {
                "type": "integer", "const": 1,
                "description": "Required configuration format version. The pre-1.0 schema may change."
            },
            "conventional": {
                "type": "object", "additionalProperties": false,
                "description": "Conventional Commit settings.",
                "properties": {
                    "types": {
                        "type": "array", "items": {"type": "string"},
                        "default": Config::default().types,
                        "description": "Replaces the allowed Type list; matching is ASCII case-insensitive. Must be nonempty when type-enum is enabled."
                    },
                    "scope-required": {
                        "type": "boolean", "default": false,
                        "description": "Enables the scope-required Rule; Rule-level enabled overrides it. Cannot be true with empty allowed-scopes."
                    },
                    "allowed-scopes": {
                        "type": "array", "items": {"type": "string"},
                        "description": "Allowed Scopes, matched exactly and case-sensitively. Setting this enables scope-enum unless overridden; an empty array permits no Scope."
                    }
                }
            },
            "display-width": {
                "type": "object", "additionalProperties": false,
                "description": "Display width calculation settings.",
                "properties": {
                    "ambiguous-width": {
                        "type": "integer", "enum": [1, 2], "default": 1,
                        "description": "Use normal (1) or CJK (2) width for characters with ambiguous display width."
                    },
                    "url-exemption": {
                        "type": "string", "enum": ["uri", "iri", "none"], "default": "uri",
                        "description": "Exempt identifier-only Body and Footer lines containing HTTP(S) URIs (uri), IRIs (iri), or neither (none) from width diagnostics."
                    }
                }
            },
            "ignore": {
                "type": "object", "additionalProperties": false,
                "description": "Ignore entire messages whose Header matches a built-in group or a custom regex-lite pattern. Regex syntax is validated by the parser.",
                "properties": {
                    "merge": {"type": "boolean", "default": true, "description": "Ignore recognized merge Headers."},
                    "revert": {"type": "boolean", "default": true, "description": "Ignore recognized revert and reapply Headers."},
                    "autosquash": {"type": "boolean", "default": true, "description": "Ignore recognized fixup, amend, and squash Headers."},
                    "header-patterns": {
                        "type": "array", "default": [],
                        "items": {"type": "string", "minLength": 1},
                        "description": "Additional nonempty regex-lite patterns searched within the first Header."
                    }
                }
            },
            "trailer": {
                "type": "object", "additionalProperties": false,
                "description": "Trailer recognition and key policy settings.",
                "properties": {
                    "additional-known-keys": {
                        "type": "array", "default": [],
                        "items": {"$ref": "#/definitions/trailer-key"},
                        "description": "Additional case-insensitive keys anchoring mixed Trailer blocks."
                    },
                    "allowed-keys": {
                        "type": "array", "items": {"$ref": "#/definitions/trailer-key"},
                        "description": "Permitted keys, combined with required-keys; omission permits any recognized key. Setting enables trailer-key-enum. These keys anchor mixed trailer blocks even when the rule is disabled."
                    },
                    "required-keys": {
                        "type": "array", "items": {"$ref": "#/definitions/trailer-key"},
                        "description": "Required keys, also permitted when allowed-keys is set. Setting enables trailer-key-required. These keys anchor mixed trailer blocks even when the rule is disabled."
                    },
                    "key-case": {
                        "type": "string", "enum": ["sentence-kebab-case", "kebab-case", "pascal-kebab-case"],
                        "description": "Case pattern for recognized trailer keys. Setting enables trailer-key-case."
                    }
                }
            },
            "rules": {
                "type": "object", "additionalProperties": false, "properties": rules,
                "description": "Rule overrides are validated even when the Rule is disabled."
            }
        },
        "definitions": {
            "trailer-key": {
                "type": "string", "pattern": "^[A-Za-z0-9]+(-[A-Za-z0-9]+)*$",
                "not": {"anyOf": [
                    {"pattern": "[^A-Za-z0-9-]"},
                    {"pattern": "^[Bb][Rr][Ee][Aa][Kk][Ii][Nn][Gg]-[Cc][Hh][Aa][Nn][Gg][Ee]$"}
                ]}
            },
            "threshold": {
                "type": "object", "additionalProperties": false,
                "required": ["limit", "severity"],
                "properties": {
                    "limit": {"type": "integer", "minimum": 0, "description": "A line violates this threshold when its width is greater than this limit."},
                    "severity": {"type": "string", "enum": ["warning", "error"], "description": "Severity reported when this threshold is exceeded."}
                }
            }
        },
        "allOf": [
            {
                "if": {
                    "required": ["conventional"],
                    "properties": {"conventional": {
                        "required": ["types"], "properties": {"types": {"maxItems": 0}}
                    }}
                },
                "then": {
                    "required": ["rules"], "properties": {"rules": {
                        "required": ["type-enum"], "properties": {"type-enum": {
                            "required": ["enabled"], "properties": {"enabled": {"const": false}}
                        }}
                    }}
                }
            },
            {
                "if": {
                    "required": ["conventional"], "properties": {"conventional": {
                        "required": ["scope-required"], "properties": {"scope-required": {"const": true}}
                    }}
                },
                "then": {"properties": {"conventional": {
                    "properties": {"allowed-scopes": {"minItems": 1}}
                }}}
            },
            {
                "if": {
                    "required": ["rules"], "properties": {"rules": {
                        "required": ["scope-enum"], "properties": {"scope-enum": {
                            "required": ["enabled"], "properties": {"enabled": {"const": true}}
                        }}
                    }}
                },
                "then": {
                    "required": ["conventional"], "properties": {"conventional": {"required": ["allowed-scopes"]}}
                }
            }
        ]
    });
    for policy in TRAILER_POLICY_METADATA {
        let id = policy.rule_id;
        let setting = policy.setting.name();
        schema["allOf"].as_array_mut().unwrap().push(json!({
            "if": {
                "required": ["rules"], "properties": {"rules": {
                    "required": [id], "properties": {id: {
                        "required": ["enabled"], "properties": {"enabled": {"const": true}}
                    }}
                }}
            },
            "then": {"required": ["trailer"], "properties": {"trailer": {"required": [setting]}}}
        }));
    }
    serde_json::to_string_pretty(&schema)
}
