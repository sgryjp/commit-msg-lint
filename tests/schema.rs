use commit_msg_lint::{
    config::{
        BreakingChangeMarkerPolicy, BreakingChangeTokenStyle, CONFIG_SCHEMA_URL, Config, RULES,
        Severity, UrlExemption,
    },
    schema::config_schema_json,
};
use serde_json::{Value, json};

fn schema() -> Value {
    serde_json::from_str(&config_schema_json().unwrap()).unwrap()
}

fn check(validator: &jsonschema::Validator, value: &Value, expected: bool) {
    let parsed = Config::parse(&value.to_string());
    assert_eq!(parsed.is_ok(), expected, "parser: {value}: {parsed:?}");
    assert_eq!(
        validator.is_valid(value),
        expected,
        "schema: {value}: {:?}",
        validator.iter_errors(value).collect::<Vec<_>>()
    );
}

#[test]
fn url_exemption_accepts_only_supported_strings_in_parser_and_schema() {
    let validator = jsonschema::draft7::new(&schema()).unwrap();
    for (name, mode) in [
        ("uri", UrlExemption::Uri),
        ("iri", UrlExemption::Iri),
        ("none", UrlExemption::None),
    ] {
        let value = json!({"version": 1, "display-width": {"url-exemption": name}});
        check(&validator, &value, true);
        assert_eq!(
            Config::parse(&value.to_string()).unwrap().url_exemption,
            mode
        );
        assert_eq!(
            serde_json::from_value::<UrlExemption>(json!(name)).unwrap(),
            mode
        );
        assert_eq!(serde_json::to_value(mode).unwrap(), json!(name));
    }

    for invalid in [
        json!({"uri": null}),
        json!({"iri": null}),
        json!({"none": null}),
        json!({"none": 123}),
        json!({}),
        json!(["none"]),
        json!(null),
        json!(123),
        json!(true),
        json!("URI"),
        json!("unknown"),
    ] {
        let value = json!({"version": 1, "display-width": {"url-exemption": invalid}});
        check(&validator, &value, false);
        assert!(serde_json::from_value::<UrlExemption>(invalid.clone()).is_err());
    }
}

#[test]
fn breaking_change_marker_policy_is_shared_by_parser_and_schema() {
    let validator = jsonschema::draft7::new(&schema()).unwrap();
    for (policy, expected) in [
        ("any", BreakingChangeMarkerPolicy::Any),
        ("require-bang", BreakingChangeMarkerPolicy::RequireBang),
        ("require-footer", BreakingChangeMarkerPolicy::RequireFooter),
        ("require-both", BreakingChangeMarkerPolicy::RequireBoth),
        ("footer-only", BreakingChangeMarkerPolicy::FooterOnly),
    ] {
        let value = json!({"version": 1, "rules": {
            "breaking-change-marker-style": {"policy": policy}
        }});
        check(&validator, &value, true);
        assert_eq!(
            Config::parse(&value.to_string())
                .unwrap()
                .breaking_change_marker_policy,
            expected
        );
    }
}

#[test]
fn breaking_change_settings_defaults_overrides_and_validation_match_schema() {
    let schema = schema();
    let validator = jsonschema::draft7::new(&schema).unwrap();
    let defaults = Config::default();
    assert_eq!(
        defaults.breaking_change_marker_policy,
        BreakingChangeMarkerPolicy::Any
    );
    assert_eq!(
        defaults.breaking_change_token_style,
        BreakingChangeTokenStyle::Any
    );
    let printed: Value = serde_json::from_str(&Config::default_json().unwrap()).unwrap();
    check(&validator, &printed, true);
    for (id, severity) in [
        ("breaking-change-marker-style", "warning"),
        ("breaking-change-token-style", "warning"),
        ("breaking-change-empty-explanation", "error"),
    ] {
        assert!(defaults.rules[id].enabled);
        assert_eq!(printed["rules"][id]["enabled"], true);
        assert_eq!(printed["rules"][id]["severity"], severity);
        assert_eq!(
            schema["properties"]["rules"]["properties"][id]["properties"]["severity"]["default"],
            severity
        );
    }
    assert_eq!(
        printed["rules"]["breaking-change-marker-style"]["policy"],
        "any"
    );
    assert_eq!(
        printed["rules"]["breaking-change-token-style"]["style"],
        "any"
    );
    let value = json!({"version": 1, "rules": {
        "breaking-change-marker-style": {"enabled": false, "severity": "error", "policy": "require-both"},
        "breaking-change-token-style": {"enabled": false, "severity": "error", "style": "hyphen-only"},
        "breaking-change-empty-explanation": {"enabled": false, "severity": "warning"}
    }});
    check(&validator, &value, true);
    let config = Config::parse(&value.to_string()).unwrap();
    assert_eq!(
        config.breaking_change_marker_policy,
        BreakingChangeMarkerPolicy::RequireBoth
    );
    assert_eq!(
        config.breaking_change_token_style,
        BreakingChangeTokenStyle::HyphenOnly
    );
    assert_eq!(
        config.rules["breaking-change-marker-style"].severity,
        Severity::Error
    );
    assert_eq!(
        config.rules["breaking-change-token-style"].severity,
        Severity::Error
    );
    assert_eq!(
        config.rules["breaking-change-empty-explanation"].severity,
        Severity::Warning
    );
    for (style, expected) in [
        ("any", BreakingChangeTokenStyle::Any),
        ("space-only", BreakingChangeTokenStyle::SpaceOnly),
        ("hyphen-only", BreakingChangeTokenStyle::HyphenOnly),
    ] {
        let value =
            json!({"version": 1, "rules": {"breaking-change-token-style": {"style": style}}});
        check(&validator, &value, true);
        assert_eq!(
            Config::parse(&value.to_string())
                .unwrap()
                .breaking_change_token_style,
            expected
        );
    }
    for (id, property, invalid) in [
        (
            "breaking-change-marker-style",
            "policy",
            json!("require-bangs"),
        ),
        ("breaking-change-marker-style", "policy", json!(null)),
        ("breaking-change-marker-style", "style", json!("any")),
        ("breaking-change-token-style", "style", json!("space")),
        ("breaking-change-token-style", "style", json!(null)),
        ("breaking-change-token-style", "policy", json!("any")),
        ("breaking-change-empty-explanation", "policy", json!("any")),
        ("breaking-change-empty-explanation", "style", json!("any")),
    ] {
        check(
            &validator,
            &json!({"version": 1, "rules": {id: {"enabled": false, property: invalid}}}),
            false,
        );
    }
}

#[test]
fn reserved_trailer_key_is_rejected_for_all_arrays_even_when_rules_are_disabled() {
    let validator = jsonschema::draft7::new(&schema()).unwrap();
    for setting in ["additional-known-keys", "allowed-keys", "required-keys"] {
        for key in ["BREAKING-CHANGE", "breaking-change", "BrEaKiNg-ChAnGe"] {
            let value = json!({"version": 1, "trailer": {setting: [key]}, "rules": {
                "trailer-key-enum": {"enabled": false}, "trailer-key-required": {"enabled": false}
            }});
            check(&validator, &value, false);
            let error = Config::parse(&value.to_string()).unwrap_err();
            assert!(error.contains(setting), "{error}");
        }
        for key in ["BREAKING-CHANGES", "Not-BREAKING-CHANGE"] {
            check(
                &validator,
                &json!({"version": 1, "trailer": {setting: [key]}}),
                true,
            );
        }
    }
}

#[test]
fn configured_trailer_policy_enables_its_rules_with_expected_severities() {
    let value = json!({"version": 1, "trailer": {
        "allowed-keys": [], "required-keys": ["Ticket"], "key-case": "kebab-case"
    }});
    let validator = jsonschema::draft7::new(&schema()).unwrap();
    check(&validator, &value, true);
    let config = Config::parse(&value.to_string()).unwrap();
    for (id, severity) in [
        (
            "trailer-key-enum",
            commit_msg_lint::config::Severity::Warning,
        ),
        (
            "trailer-key-required",
            commit_msg_lint::config::Severity::Error,
        ),
        (
            "trailer-key-case",
            commit_msg_lint::config::Severity::Warning,
        ),
    ] {
        assert!(config.rules[id].enabled, "{id}");
        assert_eq!(config.rules[id].severity, severity, "{id}");
    }
}

#[test]
fn trailer_policy_settings_and_overrides_match_schema_and_parser() {
    let validator = jsonschema::draft7::new(&schema()).unwrap();
    let defaults = Config::default();
    assert_eq!(defaults.trailer_allowed_keys, None);
    assert_eq!(defaults.trailer_required_keys, None);
    assert_eq!(defaults.trailer_key_case, None);
    let configured = Config::parse(r#"{"version":1,"trailer":{"allowed-keys":[],"required-keys":["Ticket","ticket"],"key-case":"pascal-kebab-case"}}"#).unwrap();
    assert_eq!(configured.trailer_allowed_keys, Some(vec![]));
    assert_eq!(
        configured.trailer_required_keys,
        Some(vec!["Ticket".into(), "ticket".into()])
    );
    assert_eq!(
        configured.trailer_key_case,
        Some(commit_msg_lint::config::TrailerKeyCase::PascalKebabCase)
    );
    for (setting, id, valid_setting) in [
        ("allowed-keys", "trailer-key-enum", json!([])),
        (
            "required-keys",
            "trailer-key-required",
            json!(["Ticket", "ticket"]),
        ),
        ("key-case", "trailer-key-case", json!("sentence-kebab-case")),
    ] {
        assert!(!defaults.rules[id].enabled, "{id}");
        for (present, enabled, expected) in [
            (false, None, true),
            (false, Some(false), true),
            (false, Some(true), false),
            (true, None, true),
            (true, Some(false), true),
            (true, Some(true), true),
        ] {
            let mut value =
                json!({"version": 1, "trailer": {}, "rules": {id: {"severity": "error"}}});
            if present {
                value["trailer"][setting] = valid_setting.clone();
            }
            if let Some(enabled) = enabled {
                value["rules"][id]["enabled"] = json!(enabled);
            }
            check(&validator, &value, expected);
            if expected {
                let config = Config::parse(&value.to_string()).unwrap();
                assert_eq!(
                    config.rules[id].enabled,
                    enabled.unwrap_or(present),
                    "{value}"
                );
                assert_eq!(
                    config.rules[id].severity,
                    commit_msg_lint::config::Severity::Error
                );
            }
        }
        for invalid in [json!(null), json!(42)] {
            check(
                &validator,
                &json!({"version": 1, "trailer": {setting: invalid}}),
                false,
            );
        }
    }
    for setting in ["allowed-keys", "required-keys"] {
        for (key, valid) in [
            ("Project-123", true),
            ("0", true),
            ("", false),
            ("-a", false),
            ("a--b", false),
            ("a-", false),
            ("a b", false),
            ("é", false),
            ("a\n", false),
        ] {
            check(
                &validator,
                &json!({"version": 1, "trailer": {setting: [key]}}),
                valid,
            );
        }
        check(
            &validator,
            &json!({"version": 1, "trailer": {setting: [null]}}),
            false,
        );
        let id = if setting == "allowed-keys" {
            "trailer-key-enum"
        } else {
            "trailer-key-required"
        };
        check(
            &validator,
            &json!({"version": 1, "trailer": {setting: ["bad--key"]}, "rules": {id: {"enabled": false}}}),
            false,
        );
    }
    for case in ["sentence-kebab-case", "kebab-case", "pascal-kebab-case"] {
        check(
            &validator,
            &json!({"version": 1, "trailer": {"key-case": case}}),
            true,
        );
    }
    check(
        &validator,
        &json!({"version": 1, "trailer": {"key-case": "camelCase"}}),
        false,
    );
    let defaults: Value = serde_json::from_str(&Config::default_json().unwrap()).unwrap();
    for id in [
        "trailer-key-enum",
        "trailer-key-required",
        "trailer-key-case",
    ] {
        assert!(defaults["rules"].get(id).is_none());
    }
    assert_eq!(
        Config::parse(&defaults.to_string()).unwrap(),
        Config::default()
    );
}

#[test]
fn trailer_recognition_keys_match_the_ordinary_key_grammar() {
    let schema = schema();
    let validator = jsonschema::draft7::new(&schema).unwrap();
    let properties = &schema["properties"]["trailer"]["properties"];
    assert_eq!(properties["additional-known-keys"]["default"], json!([]));
    assert!(properties.get("known-keys").is_none());
    let defaults: Value = serde_json::from_str(&Config::default_json().unwrap()).unwrap();
    assert_eq!(defaults["trailer"]["additional-known-keys"], json!([]));
    check(&validator, &defaults, true);
    for invalid in [
        json!({"version": 1, "trailer": null}),
        json!({"version": 1, "trailer": {"additional-known-keys": null}}),
        json!({"version": 1, "trailer": {"additional-known-keys": [null]}}),
        json!({"version": 1, "trailer": {"known-keys": ["Project-ID"]}}),
        json!({"version": 1, "trailer": {"known-keys": [], "additional-known-keys": []}}),
        json!({"version": 1, "trailer": {"unknown": []}}),
    ] {
        check(&validator, &invalid, false);
    }
    for (key, valid) in [
        ("Project-123", true),
        ("a", true),
        ("", false),
        ("-key", false),
        ("key--part", false),
        ("key-", false),
        ("key name", false),
        ("é", false),
        ("key\n", false),
    ] {
        check(
            &validator,
            &json!({"version": 1, "trailer": {"additional-known-keys": [key]}}),
            valid,
        );
    }
}

#[test]
fn schema_is_valid_draft7_deterministic_described_and_synchronized() {
    let output = config_schema_json().unwrap();
    assert_eq!(output, config_schema_json().unwrap());
    assert_eq!(output, include_str!("../site/commit-msg-lint.schema.json"));
    let schema = schema();
    assert_eq!(schema["$schema"], "http://json-schema.org/draft-07/schema#");
    assert_eq!(schema["allowTrailingCommas"], true);
    assert_eq!(
        schema["properties"]["display-width"]["properties"]["url-exemption"]["enum"],
        json!(["uri", "iri", "none"])
    );
    assert_eq!(
        schema["properties"]["display-width"]["properties"]["url-exemption"]["default"],
        "uri"
    );
    assert!(jsonschema::draft7::meta::is_valid(&schema));
    let properties = schema["properties"]["rules"]["properties"]
        .as_object()
        .unwrap();
    assert_eq!(properties.len(), RULES.len());
    for id in RULES {
        assert!(
            properties[*id]["description"]
                .as_str()
                .is_some_and(|s| !s.is_empty()),
            "{id}"
        );
    }
    for field in [
        "$schema",
        "version",
        "conventional",
        "display-width",
        "rules",
    ] {
        assert!(
            schema["properties"][field]["description"].is_string(),
            "{field}"
        );
    }
}

#[test]
fn generated_defaults_and_metadata_are_accepted_without_fetching_urls() {
    let validator = jsonschema::draft7::new(&schema()).unwrap();
    let output = Config::default_json().unwrap();
    let defaults: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(defaults["$schema"], CONFIG_SCHEMA_URL);
    check(&validator, &defaults, true);
    assert_eq!(Config::parse(&output).unwrap(), Config::default());
    for metadata in ["", "not a URL", "https://invalid.example/schema"] {
        let value = json!({"version": 1, "$schema": metadata});
        check(&validator, &value, true);
        assert_eq!(
            Config::parse(&value.to_string()).unwrap(),
            Config::default()
        );
    }
}

#[test]
fn ignore_settings_are_described_in_the_schema_and_generated_defaults() {
    let schema = schema();
    let validator = jsonschema::draft7::new(&schema).unwrap();
    let defaults: Value = serde_json::from_str(&Config::default_json().unwrap()).unwrap();
    assert_eq!(
        defaults["ignore"],
        json!({
            "merge": true, "revert": true, "autosquash": true, "header-patterns": []
        })
    );
    assert!(schema["properties"]["ignore"]["description"].is_string());
    for (field, default) in [
        ("merge", json!(true)),
        ("revert", json!(true)),
        ("autosquash", json!(true)),
        ("header-patterns", json!([])),
    ] {
        assert_eq!(
            schema["properties"]["ignore"]["properties"][field]["default"],
            default
        );
    }
    for valid in [
        json!({"version": 1, "ignore": {}}),
        json!({"version": 1, "ignore": {"merge": false, "header-patterns": ["^release", "日本語"]}}),
    ] {
        check(&validator, &valid, true);
    }
    for invalid in [
        json!({"version": 1, "ignore": null}),
        json!({"version": 1, "ignore": {"merge": null}}),
        json!({"version": 1, "ignore": {"revert": "false"}}),
        json!({"version": 1, "ignore": {"autosquash": 0}}),
        json!({"version": 1, "ignore": {"header-patterns": [""]}}),
        json!({"version": 1, "ignore": {"header-patterns": [null]}}),
        json!({"version": 1, "ignore": {"unknown": true}}),
    ] {
        check(&validator, &invalid, false);
    }
}

#[test]
fn schema_and_parser_agree_on_structural_configuration_constraints() {
    let validator = jsonschema::draft7::new(&schema()).unwrap();
    let valid = [
        json!({"version": 1}),
        json!({"version": 1, "conventional": {}, "display-width": {}, "rules": {}}),
        json!({"version": 1, "display-width": {"ambiguous-width": 2}}),
        json!({"version": 1, "display-width": {"url-exemption": "uri"}}),
        json!({"version": 1, "display-width": {"url-exemption": "iri"}}),
        json!({"version": 1, "display-width": {"url-exemption": "none"}}),
        json!({"version": 1, "conventional": {"allowed-scopes": []}}),
        json!({"version": 1, "conventional": {"scope-required": true}}),
        json!({"version": 1, "rules": {"scope-enum": {"enabled": false}}}),
        json!({"version": 1, "rules": {"header-max-width": {"thresholds": [{"limit": 0, "severity": "warning"}, {"limit": 80, "severity": "error"}]}}}),
        json!({"version": 1, "rules": {"body-max-width": {"severity": "warning"}, "trailer-max-width": {"thresholds": [{"limit": 72, "severity": "error"}]}}}),
    ];
    let invalid = [
        json!({}),
        json!([]),
        json!(null),
        json!({"version": 2}),
        json!({"version": "1"}),
        json!({"version": 1, "$schema": null}),
        json!({"version": 1, "$schema": 1}),
        json!({"version": 1, "unknown": 0}),
        json!({"version": 1, "conventional": null}),
        json!({"version": 1, "conventional": {"unknown": 0}}),
        json!({"version": 1, "conventional": {"types": null}}),
        json!({"version": 1, "conventional": {"types": [1]}}),
        json!({"version": 1, "conventional": {"scope-required": null}}),
        json!({"version": 1, "conventional": {"allowed-scopes": null}}),
        json!({"version": 1, "conventional": {"allowed-scopes": [false]}}),
        json!({"version": 1, "display-width": null}),
        json!({"version": 1, "display-width": {"unknown": 0}}),
        json!({"version": 1, "display-width": {"ambiguous-width": null}}),
        json!({"version": 1, "display-width": {"ambiguous-width": 0}}),
        json!({"version": 1, "display-width": {"ambiguous-width": 3}}),
        json!({"version": 1, "display-width": {"url-exemption": null}}),
        json!({"version": 1, "display-width": {"url-exemption": "URI"}}),
        json!({"version": 1, "display-width": {"url-exemption": "other"}}),
        json!({"version": 1, "conventional": {"types": []}}),
        json!({"version": 1, "rules": {"scope-enum": {"enabled": true}}}),
        json!({"version": 1, "rules": null}),
        json!({"version": 1, "rules": {"unknown": {}}}),
        json!({"version": 1, "rules": {"footer-max-width": {}}}),
        json!({"version": 1, "rules": {"type-case": null}}),
        json!({"version": 1, "rules": {"type-case": {"unknown": true}}}),
        json!({"version": 1, "rules": {"type-case": {"enabled": null}}}),
        json!({"version": 1, "rules": {"type-case": {"severity": null}}}),
        json!({"version": 1, "rules": {"type-case": {"severity": "fatal"}}}),
        json!({"version": 1, "rules": {"header-max-width": {"thresholds": null}}}),
        json!({"version": 1, "rules": {"header-max-width": {"thresholds": []}}}),
        json!({"version": 1, "rules": {"header-max-width": {"thresholds": [null]}}}),
        json!({"version": 1, "rules": {"header-max-width": {"thresholds": [{"severity": "error"}]}}}),
        json!({"version": 1, "rules": {"header-max-width": {"thresholds": [{"limit": 1}]}}}),
        json!({"version": 1, "rules": {"header-max-width": {"thresholds": [{"limit": -1, "severity": "error"}]}}}),
        json!({"version": 1, "rules": {"header-max-width": {"thresholds": [{"limit": 0.5, "severity": "error"}]}}}),
        json!({"version": 1, "rules": {"header-max-width": {"thresholds": [{"limit": 0, "severity": null}]}}}),
        json!({"version": 1, "rules": {"header-max-width": {"thresholds": [{"limit": 1, "severity": "error", "extra": 0}]}}}),
        json!({"version": 1, "rules": {"body-max-width": {"enabled": false, "severity": "error", "thresholds": [{"limit": 1, "severity": "error"}]}}}),
    ];
    for value in valid {
        check(&validator, &value, true);
    }
    for value in invalid {
        check(&validator, &value, false);
    }
}

#[test]
fn every_rule_has_exactly_its_supported_properties() {
    let schema = schema();
    let validator = jsonschema::draft7::new(&schema).unwrap();
    let defaults = Config::default();
    let printed: Value = serde_json::from_str(&Config::default_json().unwrap()).unwrap();
    assert_eq!(
        defaults.rules["trailer-max-width"].thresholds,
        [commit_msg_lint::config::Threshold {
            limit: 100,
            severity: Severity::Warning,
        }]
    );
    assert_eq!(
        printed["rules"]["trailer-max-width"]["thresholds"],
        json!([{"limit": 100, "severity": "warning"}])
    );
    assert_eq!(
        schema["properties"]["rules"]["properties"]["trailer-max-width"]["properties"]["severity"]
            ["default"],
        "warning"
    );
    assert_eq!(
        Config::parse(r#"{"version":1,"rules":{"footer-max-width":{}}}"#).unwrap_err(),
        "unknown rule: footer-max-width"
    );
    check(
        &validator,
        &json!({"version":1,"rules":{"footer-max-width":{}}}),
        false,
    );
    for &id in RULES {
        let header_width = id == "header-max-width";
        let line_width = ["body-max-width", "trailer-max-width"].contains(&id);
        for (rule, expected) in [
            (json!({}), true),
            (json!({"enabled": false}), true),
            (json!({"severity": "warning"}), !header_width),
            (
                json!({"thresholds": [{"limit": 10, "severity": "warning"}]}),
                header_width || line_width,
            ),
            (
                json!({"severity": "warning", "thresholds": [{"limit": 10, "severity": "warning"}]}),
                false,
            ),
        ] {
            let value = json!({"version": 1, "rules": {id: rule}});
            check(&validator, &value, expected);
        }
    }
}

#[test]
fn cross_field_combinations_match_parser_including_default_and_overridden_rule_states() {
    let validator = jsonschema::draft7::new(&schema()).unwrap();
    for types in [None, Some(json!([])), Some(json!(["feat"]))] {
        for required in [None, Some(false), Some(true)] {
            for scopes in [None, Some(json!([])), Some(json!(["cli"]))] {
                for type_enabled in [None, Some(false), Some(true)] {
                    for scope_enabled in [None, Some(false), Some(true)] {
                        for required_enabled in [None, Some(false), Some(true)] {
                            let mut value = json!({"version": 1, "conventional": {}, "rules": {}});
                            if let Some(v) = &types {
                                value["conventional"]["types"] = v.clone();
                            }
                            if let Some(v) = required {
                                value["conventional"]["scope-required"] = json!(v);
                            }
                            if let Some(v) = &scopes {
                                value["conventional"]["allowed-scopes"] = v.clone();
                            }
                            for (id, enabled) in [
                                ("type-enum", type_enabled),
                                ("scope-enum", scope_enabled),
                                ("scope-required", required_enabled),
                            ] {
                                if let Some(enabled) = enabled {
                                    value["rules"][id] = json!({"enabled": enabled});
                                }
                            }
                            let expected = !(types == Some(json!([]))
                                && type_enabled != Some(false)
                                || required == Some(true) && scopes == Some(json!([]))
                                || scope_enabled == Some(true) && scopes.is_none());
                            check(&validator, &value, expected);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn parser_checks_ordering_and_jsonc_syntax_beyond_schema_validation() {
    let validator = jsonschema::draft7::new(&schema()).unwrap();
    for value in [
        json!({"version": 1, "rules": {"header-max-width": {"thresholds": [{"limit": 10, "severity": "warning"}, {"limit": 10, "severity": "error"}]}}}),
        json!({"version": 1, "rules": {"body-max-width": {"thresholds": [{"limit": 10, "severity": "error"}, {"limit": 20, "severity": "warning"}]}}}),
    ] {
        assert!(validator.is_valid(&value));
        assert!(Config::parse(&value.to_string()).is_err());
    }
    assert!(Config::parse("{\"version\":1,\"version\":1}").is_err());
    assert!(Config::parse("{\"version\":1,\"$schema\":\"a\",\"$schema\":\"b\"}").is_err());
    assert!(Config::parse("{ // comment\n \"version\":1, }").is_ok());
}
