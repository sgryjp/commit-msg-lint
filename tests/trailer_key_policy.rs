use commit_msg_lint::config::Config;
use commit_msg_lint::config::Severity;
use commit_msg_lint::lint::{lint, lint_filtered};

#[test]
fn disallowed_recognized_keys_are_reported_on_each_key() {
    let config = Config::parse(r#"{"version":1,"trailer":{"allowed-keys":["Refs"]}}"#).unwrap();
    let input = "feat: change\n\nReviewed-by: Alice\nReviewed-by: Bob\n";
    let diagnostics: Vec<_> = lint(input, &config)
        .into_iter()
        .filter(|d| d.rule == "trailer-key-enum")
        .map(|d| (d.line, d.range))
        .collect();
    assert_eq!(diagnostics, vec![(3, 14..25), (4, 33..44)]);
}

#[test]
fn configured_keys_anchor_mixed_blocks_even_when_policy_is_disabled() {
    for (setting, rule) in [
        ("allowed-keys", "trailer-key-enum"),
        ("required-keys", "trailer-key-required"),
    ] {
        for disabled in [false, true] {
            let config = Config::parse(&format!(r#"{{"version":1,"trailer":{{"{setting}":["Project-ID"]}},"rules":{{"{rule}":{{"enabled":{}}}}}}}"#, !disabled)).unwrap();
            for (prose_count, recognized) in [(3, true), (4, false)] {
                let input = format!(
                    "feat: change\n\n{}Project-ID:#1\n",
                    "prose\n".repeat(prose_count)
                );
                let diagnostics = lint(&input, &config);
                assert_eq!(
                    diagnostics.iter().any(|d| d.rule == "trailer-format"),
                    recognized,
                    "{setting}, disabled={disabled}, prose={prose_count}"
                );
                assert_eq!(
                    diagnostics.iter().any(|d| d.rule == "section-separator"),
                    recognized
                );
                if setting == "required-keys" && !disabled {
                    assert_eq!(
                        diagnostics.iter().any(|d| d.rule == "trailer-key-required"),
                        !recognized
                    );
                }
            }
        }
    }
}

#[test]
fn configured_keys_apply_to_all_trailers_but_not_unconsumed_prose() {
    let config = Config::parse(
        r#"{"version":1,"trailer":{"allowed-keys":["Project-ID"],"required-keys":["Ticket"]}}"#,
    )
    .unwrap();
    let all_trailers = format!(
        "feat: change\n\nProject-ID: {}\nTicket: 42\nExternal-Ref: 123\n",
        "x".repeat(100)
    );
    let diagnostics = lint(&all_trailers, &config);
    let disallowed: Vec<_> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.rule == "trailer-key-enum")
        .map(|diagnostic| &all_trailers[diagnostic.range.clone()])
        .collect();
    assert_eq!(disallowed, vec!["External-Ref"]);
    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| diagnostic.rule == "trailer-key-required")
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.rule == "trailer-max-width" && diagnostic.line == 3)
    );
    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| diagnostic.rule == "body-max-width" && diagnostic.line == 3)
    );

    let unconsumed = format!(
        "feat: change\n\n{}Project-ID: {}\n",
        "prose\n".repeat(4),
        "x".repeat(80)
    );
    let diagnostics = lint(&unconsumed, &config);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.rule == "trailer-key-required" && diagnostic.line == 1)
    );
    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| diagnostic.rule == "trailer-key-enum")
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.rule == "body-max-width" && diagnostic.line == 7)
    );
    assert!(
        !diagnostics
            .iter()
            .any(|diagnostic| diagnostic.rule == "trailer-max-width" && diagnostic.line == 7)
    );
}

#[test]
fn required_keys_are_implicitly_allowed_without_restricting_required_only_configuration() {
    for (trailer, disabled, expected) in [
        (r#"{"required-keys":["Ticket"]}"#, false, vec![]),
        (
            r#"{"allowed-keys":[],"required-keys":["Ticket"]}"#,
            false,
            vec!["Refs"],
        ),
        (
            r#"{"allowed-keys":["refs"],"required-keys":["Ticket"]}"#,
            true,
            vec![],
        ),
        (r#"{"allowed-keys":[]}"#, false, vec!["ticket", "Refs"]),
        (r#"{}"#, false, vec![]),
    ] {
        let rules = if disabled {
            r#", "rules":{"trailer-key-required":{"enabled":false}}"#
        } else {
            ""
        };
        let config =
            Config::parse(&format!(r#"{{"version":1,"trailer":{trailer}{rules}}}"#)).unwrap();
        let input = "feat: change\n\nticket: \nRefs: value\n";
        let actual: Vec<_> = lint(input, &config)
            .into_iter()
            .filter(|d| d.rule == "trailer-key-enum")
            .map(|d| &input[d.range])
            .collect();
        assert_eq!(actual, expected, "{trailer}");
    }
}

#[test]
fn diagnostics_are_independent_and_keep_original_filtered_ranges() {
    let config = Config::parse(r#"{"version":1,"trailer":{"allowed-keys":[],"required-keys":["Ticket"],"key-case":"kebab-case"},"rules":{"trailer-key-enum":{"severity":"error"}}}"#).unwrap();
    for newline in ["\n", "\r\n"] {
        let input = ["# comment", "feat: change", "", "Refs:", ""].join(newline);
        let diagnostics = lint_filtered(&input, &config, "#", true, false);
        let actual: Vec<_> = diagnostics
            .iter()
            .map(|d| (d.rule, d.line, d.severity, &input[d.range.clone()]))
            .collect();
        assert!(actual.contains(&("trailer-key-required", 2, Severity::Error, "")));
        assert!(actual.contains(&("trailer-key-enum", 4, Severity::Error, "Refs")));
        assert!(actual.contains(&("trailer-key-case", 4, Severity::Warning, "Refs")));
        assert!(
            actual
                .iter()
                .any(|d| d.0 == "trailer-empty-value" && d.1 == 4)
        );
        let missing = diagnostics
            .iter()
            .find(|d| d.rule == "trailer-key-required")
            .unwrap();
        assert_eq!(
            missing.range,
            input.find("feat:").unwrap()..input.find("feat:").unwrap()
        );
    }
}

#[test]
fn malformed_separator_does_not_suppress_key_diagnostics() {
    let config =
        Config::parse(r#"{"version":1,"trailer":{"allowed-keys":[],"key-case":"kebab-case"}}"#)
            .unwrap();
    let diagnostics = lint("feat: change\n\nRefs:value\n", &config);
    for rule in ["trailer-format", "trailer-key-enum", "trailer-key-case"] {
        assert!(diagnostics.iter().any(|d| d.rule == rule), "{rule}");
    }
}

#[test]
fn present_empty_value_counts_even_with_different_key_case() {
    let config = Config::parse(r#"{"version":1,"trailer":{"required-keys":["Ticket"]}}"#).unwrap();
    let diagnostics = lint("feat: change\n\ntICKET:\n", &config);
    assert!(!diagnostics.iter().any(|d| d.rule == "trailer-key-required"));
    assert!(diagnostics.iter().any(|d| d.rule == "trailer-empty-value"));
    assert!(lint("Merge branch feature", &config).is_empty());
}

#[test]
fn anchored_mixed_paragraph_retains_body_prose_and_trailer_widths() {
    let config = Config::parse(r#"{"version":1,"trailer":{"allowed-keys":["Ticket"]}}"#).unwrap();
    let prose = "p".repeat(80);
    let input = format!("feat: change\n\n{prose}\nTicket: {}\n", "x".repeat(100));
    let diagnostics = lint(&input, &config);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "body-max-width" && d.line == 3)
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "trailer-max-width" && d.line == 4)
    );
}

#[test]
fn header_only_and_fully_filtered_inputs_report_missing_at_header_start() {
    let config = Config::parse(r#"{"version":1,"trailer":{"required-keys":["Ticket"]}}"#).unwrap();
    let raw = lint("feat: change", &config);
    let diagnostic = raw
        .iter()
        .find(|d| d.rule == "trailer-key-required")
        .unwrap();
    assert_eq!((diagnostic.line, diagnostic.range.clone()), (1, 0..0));
    let filtered = lint_filtered("# comment\n", &config, "#", true, false);
    let diagnostic = filtered
        .iter()
        .find(|d| d.rule == "trailer-key-required")
        .unwrap();
    assert_eq!((diagnostic.line, diagnostic.range.clone()), (1, 0..0));
}

#[test]
fn headings_and_cherry_pick_markers_are_not_ordinary_keys() {
    let config =
        Config::parse(r#"{"version":1,"trailer":{"allowed-keys":[],"key-case":"kebab-case"}}"#)
            .unwrap();
    for input in [
        "feat: change\n\nBREAKING CHANGE: detail\n",
        "feat: change\n\n(cherry picked from commit abc)\n",
    ] {
        assert!(
            !lint(input, &config)
                .iter()
                .any(|d| d.rule.starts_with("trailer-key-"))
        );
    }
}

#[test]
fn case_patterns_check_first_letters_even_after_digits() {
    for (pattern, keys, expected) in [
        (
            "sentence-kebab-case",
            "1Ab-2cd\n1ab-2cd\n1Ab-2Cd\n123-456",
            vec![4, 5],
        ),
        (
            "kebab-case",
            "1ab-2cd\n1Ab-2cd\n1ab-2Cd\n123-456",
            vec![4, 5],
        ),
        (
            "pascal-kebab-case",
            "1Ab-2Cd\n1ab-2Cd\n1Ab-2cd\n123-456",
            vec![4, 5],
        ),
    ] {
        let config = Config::parse(&format!(
            r#"{{"version":1,"trailer":{{"key-case":"{pattern}"}}}}"#
        ))
        .unwrap();
        let input = format!(
            "feat: change\n\n{}",
            keys.lines()
                .map(|key| format!("{key}: value\n"))
                .collect::<String>()
        );
        let actual: Vec<_> = lint(&input, &config)
            .into_iter()
            .filter(|d| d.rule == "trailer-key-case")
            .map(|d| d.line)
            .collect();
        assert_eq!(actual, expected, "{pattern}");
    }
}

#[test]
fn missing_required_keys_are_deduplicated_and_reported_at_the_header() {
    let config = Config::parse(
        r#"{"version":1,"trailer":{"required-keys":["Ticket", "tICKET", "Reviewed-by"]}}"#,
    )
    .unwrap();
    let input = "feat: change\n\nprose\nTicket: value\nmore prose\nmore prose\nmore prose\n";
    let actual: Vec<_> = lint(input, &config)
        .into_iter()
        .filter(|d| d.rule == "trailer-key-required")
        .map(|d| (d.line, d.range, d.message))
        .collect();
    assert_eq!(
        actual,
        vec![
            (
                1,
                0..0,
                "required trailer key Ticket is missing".to_string()
            ),
            (
                1,
                0..0,
                "required trailer key Reviewed-by is missing".to_string()
            ),
        ]
    );
}
