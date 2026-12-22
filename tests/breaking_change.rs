use commit_msg_lint::{
    config::{Config, Severity},
    lint::lint,
};

#[test]
fn both_breaking_footer_spellings_require_an_explanation_by_default() {
    for token in ["BREAKING CHANGE", "BREAKING-CHANGE"] {
        let input = format!("feat: change\n\n{token}:\n");
        let diagnostics = lint(&input, &Config::default());
        assert_eq!(
            diagnostics
                .iter()
                .map(|d| (d.line, d.rule, d.severity))
                .collect::<Vec<_>>(),
            vec![(3, "breaking-change-empty-explanation", Severity::Error)],
            "{token}"
        );
    }
}

fn config(policy: &str, style: &str) -> Config {
    Config::parse(&format!(r#"{{"version":1,"rules":{{"breaking-change-marker-style":{{"policy":"{policy}"}},"breaking-change-token-style":{{"style":"{style}"}}}}}}"#)).unwrap()
}

fn selected(
    input: &str,
    config: &Config,
    rule: &str,
) -> Vec<(usize, std::ops::Range<usize>, Severity)> {
    lint(input, config)
        .into_iter()
        .filter(|d| d.rule == rule)
        .map(|d| (d.line, d.range, d.severity))
        .collect()
}

#[test]
fn marker_policy_matrix_and_positions() {
    let inputs = [
        "feat: change",
        "feat!: change",
        "feat: change\n\nBREAKING CHANGE: reason",
        "feat!: change\n\nBREAKING CHANGE: reason",
    ];
    for (policy, expected) in [
        ("any", [false, false, false, false]),
        ("require-bang", [false, false, true, false]),
        ("require-footer", [false, true, false, false]),
        ("require-both", [false, true, true, false]),
        ("footer-only", [false, true, false, true]),
    ] {
        let config = config(policy, "any");
        for (i, input) in inputs.iter().enumerate() {
            let actual = selected(input, &config, "breaking-change-marker-style");
            assert_eq!(!actual.is_empty(), expected[i], "{policy} {input}");
            if expected[i] {
                let range = match (policy, i) {
                    ("footer-only", _) => 4..5,
                    (_, 1) => 0..0,
                    _ => 4..4,
                };
                assert_eq!(actual, vec![(1, range, Severity::Warning)]);
            }
        }
    }
}

#[test]
fn token_styles_apply_independently_to_each_footer() {
    let input = "feat: change\n\nBREAKING CHANGE: old\nBREAKING-CHANGE: new";
    for (style, expected) in [
        ("any", vec![]),
        ("space-only", vec![(4, 35..50, Severity::Warning)]),
        ("hyphen-only", vec![(3, 14..29, Severity::Warning)]),
    ] {
        assert_eq!(
            selected(input, &config("any", style), "breaking-change-token-style"),
            expected,
            "{style}"
        );
    }
}

#[test]
fn malformed_or_empty_footers_count_as_markers_and_rules_are_independent() {
    let config = Config::parse(r#"{"version":1,"rules":{"breaking-change-marker-style":{"policy":"require-both"},"breaking-change-token-style":{"style":"hyphen-only","enabled":false},"breaking-change-empty-explanation":{"severity":"warning"}}}"#).unwrap();
    let input = "feat: change\n\nBREAKING CHANGE :\nBREAKING-CHANGE:detail";
    let diagnostics = lint(input, &config);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "breaking-change-marker-style" && d.range == (4..4))
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.rule == "breaking-change-empty-explanation"
                && d.line == 3
                && d.severity == Severity::Warning)
    );
    assert_eq!(
        diagnostics
            .iter()
            .filter(|d| d.rule == "trailer-format")
            .count(),
        2
    );
    assert!(
        !diagnostics
            .iter()
            .any(|d| d.rule == "breaking-change-token-style" || d.rule == "trailer-empty-value")
    );
}

#[test]
fn recognition_requires_uppercase_colon_and_a_footer_boundary() {
    let c = config("require-bang", "any");
    for text in [
        "BREAKING CHANGE",
        "BREAKING CHANGE #42",
        "breaking change: value",
        "breaking-change: value",
        "prose\nBREAKING CHANGE: value",
    ] {
        assert!(
            selected(
                &format!("feat: change\n\n{text}"),
                &c,
                "breaking-change-marker-style"
            )
            .is_empty(),
            "{text}"
        );
    }
    for text in [
        "BREAKING CHANGE:reason",
        "BREAKING-CHANGE : reason",
        "Refs #42\nBREAKING CHANGE:",
    ] {
        assert_eq!(
            selected(
                &format!("feat: change\n\n{text}"),
                &c,
                "breaking-change-marker-style"
            )
            .len(),
            1,
            "{text}"
        );
    }
}

#[test]
fn explanation_can_span_blank_lines_but_stops_at_other_items() {
    for token in ["BREAKING CHANGE", "BREAKING-CHANGE"] {
        for explanation in ["\nexplanation", "\n\nexplanation", "  explanation\nnext"] {
            let input = format!("feat: change\n\n{token}:{explanation}");
            assert!(
                selected(
                    &input,
                    &Config::default(),
                    "breaking-change-empty-explanation"
                )
                .is_empty(),
                "{input:?}"
            );
        }
        for explanation in [
            "",
            "\n\u{3000}",
            "\nRefs #42",
            "\n(cherry picked from commit abc)",
        ] {
            let input = format!("feat: change\n\n{token}:{explanation}");
            assert_eq!(
                selected(
                    &input,
                    &Config::default(),
                    "breaking-change-empty-explanation"
                )
                .len(),
                1,
                "{input:?}"
            );
        }
    }
}

#[test]
fn malformed_structure_suppresses_only_the_applicable_checks() {
    let c = config("require-bang", "hyphen-only");
    let invalid_header = "not a header\n\nBREAKING CHANGE:";
    assert!(selected(invalid_header, &c, "breaking-change-marker-style").is_empty());
    assert_eq!(
        selected(invalid_header, &c, "breaking-change-empty-explanation").len(),
        1
    );
    assert_eq!(
        selected(invalid_header, &c, "breaking-change-token-style").len(),
        1
    );
    let missing_blank = "feat!: change\nBREAKING CHANGE:";
    assert!(selected(missing_blank, &c, "breaking-change-marker-style").is_empty());
    assert!(selected(missing_blank, &c, "breaking-change-empty-explanation").is_empty());
    assert_eq!(selected(missing_blank, &c, "section-separator").len(), 1);
}

#[test]
fn adjacent_footer_items_do_not_require_a_separator_but_body_does() {
    for input in [
        "feat: change\n\nBREAKING CHANGE: reason\nRefs #42\nSigned-off-by: name",
        "feat: change\n\nBREAKING CHANGE: reason\nSigned-off-by: name",
    ] {
        assert!(
            selected(input, &Config::default(), "section-separator").is_empty(),
            "{input}"
        );
    }
    assert_eq!(
        selected(
            "feat: change\n\nbody\nSigned-off-by: name",
            &Config::default(),
            "section-separator"
        )
        .len(),
        1
    );
}

#[test]
fn separator_validation_is_identical_for_both_tokens() {
    for token in ["BREAKING CHANGE", "BREAKING-CHANGE"] {
        for (suffix, invalid) in [
            (":detail", true),
            (" : detail", true),
            (":\tdetail", true),
            (":  detail", false),
            (":\nreason", false),
        ] {
            let input = format!("feat: change\n\n{token}{suffix}");
            assert_eq!(
                !selected(&input, &Config::default(), "trailer-format").is_empty(),
                invalid,
                "{input:?}"
            );
        }
    }
}

#[test]
fn breaking_change_and_body_widths_use_body_policy_without_duplicate_diagnostics() {
    let c = Config::parse(r#"{"version":1,"rules":{"body-max-width":{"thresholds":[{"limit":4,"severity":"error"}]},"trailer-max-width":{"thresholds":[{"limit":20,"severity":"warning"}]}}}"#).unwrap();
    let input = "feat: change\n\nbody prose\n\nBREAKING CHANGE: reason\nあああああああああああ\nRefs: 12345678901234567890";
    let ds = lint(input, &c);
    let widths: Vec<_> = ds
        .iter()
        .filter(|d| d.rule.ends_with("max-width"))
        .map(|d| (d.line, d.rule, d.severity))
        .collect();
    assert_eq!(
        widths,
        vec![
            (3, "body-max-width", Severity::Error),
            (5, "body-max-width", Severity::Error),
            (6, "body-max-width", Severity::Error),
            (7, "trailer-max-width", Severity::Warning)
        ]
    );
}

#[test]
fn filtered_crlf_positions_point_into_original_input() {
    let input = "# comment\r\nfeat: change\r\n# ignored\r\n\r\nBREAKING CHANGE:\r\n";
    let c = config("require-bang", "hyphen-only");
    let ds = commit_msg_lint::lint::lint_filtered(input, &c, "#", true, true);
    let marker = ds
        .iter()
        .find(|d| d.rule == "breaking-change-marker-style")
        .unwrap();
    assert_eq!((marker.line, marker.range.clone()), (2, 15..15));
    for rule in [
        "breaking-change-token-style",
        "breaking-change-empty-explanation",
    ] {
        let d = ds.iter().find(|d| d.rule == rule).unwrap();
        assert_eq!(d.line, 5);
        assert_eq!(&input[d.range.clone()], "BREAKING CHANGE");
    }
}

#[test]
fn general_footer_sequence_allows_header_blanks_and_adjacent_items() {
    for input in [
        "feat: change\n\n\nRefs #42\nBREAKING CHANGE: reason",
        "feat: change\n\nRefs: 42\nBREAKING CHANGE: reason",
        "feat: change\n\nRefs #42\nBREAKING CHANGE: reason",
    ] {
        assert!(
            selected(input, &Config::default(), "section-separator").is_empty(),
            "{input}"
        );
    }
    let c = Config::parse(r#"{"version":1,"rules":{"body-max-width":{"thresholds":[{"limit":4,"severity":"error"}]},"trailer-max-width":{"thresholds":[{"limit":100,"severity":"error"}]}}}"#).unwrap();
    assert_eq!(
        selected(
            "feat: change\n\n\nRefs #42\nBREAKING CHANGE: reason",
            &c,
            "body-max-width"
        )
        .len(),
        2
    );
}
