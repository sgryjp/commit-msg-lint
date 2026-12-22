use commit_msg_lint::{
    config::{Config, Severity},
    lint::{lint, lint_filtered},
};

fn diagnostics(input: &str) -> Vec<(usize, &'static str, Severity)> {
    lint(input, &Config::default())
        .into_iter()
        .map(|d| (d.line, d.rule, d.severity))
        .collect()
}

#[test]
fn missing_header_separator_is_reported_without_reclassifying_following_prose() {
    let input = format!("feat: change\nRefs: {}", "x".repeat(73));
    assert_eq!(
        diagnostics(&input),
        vec![
            (2, "body-max-width", Severity::Error),
            (2, "section-separator", Severity::Error),
        ]
    );
}

#[test]
fn c_sharp_prose_remains_body_before_final_trailers() {
    let input = format!("feat: change\n\nC# {}\n\nRefs: ok\n", "x".repeat(72));
    assert_eq!(
        diagnostics(&input),
        vec![(3, "body-max-width", Severity::Error)]
    );
    let input = format!("feat: change\n\nC# {}\n", "x".repeat(72));
    assert_eq!(
        diagnostics(&input),
        vec![(3, "body-max-width", Severity::Error)]
    );
}

#[test]
fn ordinary_trailers_in_breaking_explanation_keep_their_width_rule() {
    let config = Config::parse(
        r#"{"version":1,"rules":{"body-max-width":{"thresholds":[{"limit":72,"severity":"error"}]},"trailer-max-width":{"thresholds":[{"limit":72,"severity":"warning"}]}}}"#,
    )
    .unwrap();
    let input = format!(
        "feat: change\n\nBREAKING CHANGE: new API\n{}\nRefs: {}\nSigned-off-by: name\n",
        "x".repeat(73),
        "x".repeat(73)
    );
    let actual: Vec<_> = lint(&input, &config)
        .into_iter()
        .filter(|diagnostic| diagnostic.rule.ends_with("max-width"))
        .map(|diagnostic| (diagnostic.line, diagnostic.rule, diagnostic.severity))
        .collect();
    assert_eq!(
        actual,
        vec![
            (4, "body-max-width", Severity::Error),
            (5, "trailer-max-width", Severity::Warning),
        ]
    );
}

#[test]
fn breaking_change_footer_uses_body_width_and_bare_phrase_remains_body() {
    let config = Config::parse(
        r#"{"version":1,"rules":{"body-max-width":{"thresholds":[{"limit":10,"severity":"error"}]},"trailer-max-width":{"thresholds":[{"limit":100,"severity":"error"}]}}}"#,
    )
    .unwrap();
    let actual: Vec<_> = lint("feat: change\n\nBREAKING CHANGE: detail\n", &config)
        .into_iter()
        .map(|d| (d.line, d.rule, d.severity))
        .collect();
    assert_eq!(actual, vec![(3, "body-max-width", Severity::Error)]);
    assert!(diagnostics("feat: change\n\nBREAKING CHANGE\n").is_empty());
}

#[test]
fn breaking_change_footers_allow_multiple_header_blanks_and_check_each_delimiter() {
    assert!(diagnostics("feat: change\n\n\nBREAKING CHANGE: detail\n").is_empty());
    assert_eq!(
        diagnostics("feat: change\n\nBREAKING CHANGE: detail\n\nBREAKING CHANGE:x\n"),
        vec![(5, "trailer-format", Severity::Error)]
    );
}

#[test]
fn rejected_trailer_candidate_is_body_and_needs_exactly_one_header_blank() {
    assert_eq!(
        diagnostics("feat: change\n\n\nNote: prose\nmore prose\n"),
        vec![(3, "section-separator", Severity::Error)]
    );
}

#[test]
fn malformed_recognized_trailer_separator_is_reported() {
    assert_eq!(
        diagnostics("feat: change\n\nRefs:value\n"),
        vec![(3, "trailer-format", Severity::Error)]
    );
}

#[test]
fn breaking_footer_and_its_explanation_use_body_width() {
    let input = format!(
        "feat: change\n\nBREAKING CHANGE: {}\n{}\n",
        "x".repeat(72),
        "x".repeat(73)
    );
    assert_eq!(
        diagnostics(&input),
        vec![
            (3, "body-max-width", Severity::Error),
            (4, "body-max-width", Severity::Error)
        ]
    );
}

#[test]
fn blanks_and_terminal_newlines_define_boundaries_without_phantom_body() {
    for input in [
        "feat: change",
        "feat: change\n",
        "feat: change\n\nbody\n",
        "feat: change\n\n\nRefs: value\n\n\n",
        "feat: change\n\nbody\n\n\nRefs: value\n",
    ] {
        assert_eq!(diagnostics(input), vec![], "{input:?}");
    }
    assert_eq!(
        diagnostics("feat: change\n\n\nbody"),
        vec![(3, "section-separator", Severity::Error)]
    );
    assert_eq!(
        diagnostics("feat: change\n \nbody"),
        vec![(2, "line-trailing-whitespace", Severity::Error)]
    );
}

#[test]
fn final_unknown_only_trailers_use_the_default_trailer_threshold_but_mixed_prose_uses_body_width() {
    let value = "x".repeat(73);
    let input = format!("feat: change\n\nUnknown: {value}\nOther: ok\n\n");
    assert_eq!(diagnostics(&input), vec![]);
    let input = format!("feat: change\n\nUnknown: {value}\nprose\n");
    assert_eq!(
        diagnostics(&input),
        vec![(3, "body-max-width", Severity::Error)]
    );
}

#[test]
fn known_key_threshold_ignores_continuations_and_preserves_prose_width() {
    let value = "x".repeat(73);
    for continuation in ["", " short continuation\n another\n"] {
        let accepted =
            format!("feat: change\n\n{value}\nsecond\nthird\nsIgNeD-oFf-bY: name\n{continuation}");
        assert_eq!(
            diagnostics(&accepted),
            vec![
                (3, "body-max-width", Severity::Error),
                (6, "section-separator", Severity::Error),
            ]
        );
        let rejected = format!(
            "feat: change\n\n{value}\nsecond\nthird\nfourth\nsIgNeD-oFf-bY: {value}\n{continuation}"
        );
        assert_eq!(
            diagnostics(&rejected),
            vec![
                (3, "body-max-width", Severity::Error),
                (7, "body-max-width", Severity::Error),
            ]
        );
    }
}

#[test]
fn each_builtin_key_anchors_mixed_blocks_at_but_not_below_the_threshold() {
    for key in [
        "Signed-off-by",
        "Co-authored-by",
        "Reviewed-by",
        "Acked-by",
        "Tested-by",
        "Reported-by",
        "Suggested-by",
        "Helped-by",
        "Approved-by",
        "Refs",
        "on-behalf-of",
    ] {
        let mixed_case: String = key
            .chars()
            .enumerate()
            .map(|(i, c)| {
                if i % 2 == 0 {
                    c.to_ascii_uppercase()
                } else {
                    c.to_ascii_lowercase()
                }
            })
            .collect();
        for variant in [key, mixed_case.as_str(), &key.to_ascii_uppercase()] {
            let value = "x".repeat(73);
            let accepted =
                format!("feat: change\n\none\ntwo\nthree\n{variant}: {value}\n continuation\n");
            assert_eq!(
                diagnostics(&accepted),
                vec![(6, "section-separator", Severity::Error)],
                "{variant}: 25% boundary"
            );
            let rejected = format!(
                "feat: change\n\none\ntwo\nthree\nfour\n{variant}: {value}\n continuation\n"
            );
            assert_eq!(
                diagnostics(&rejected),
                vec![(7, "body-max-width", Severity::Error),],
                "{variant}: below 25%"
            );
        }
    }
}

#[test]
fn refs_anchors_mixed_blocks_but_still_requires_a_valid_separator() {
    assert_eq!(
        diagnostics("feat: change\n\nprose\nRefs:#123\n"),
        vec![
            (4, "section-separator", Severity::Error),
            (4, "trailer-format", Severity::Error),
        ]
    );
    assert!(diagnostics("feat: change\n\nprose\nRefs #123\n").is_empty());
}

#[test]
fn unregistered_keys_do_not_anchor_mixed_blocks_even_above_the_threshold() {
    for key in [
        "Fixes",
        "Link",
        "Cc",
        "Co-developed-by",
        "Reviewed",
        "Reviewed-by-extra",
        "Other",
    ] {
        let input = format!("feat: change\n\nprose\n{key}: {}\n", "x".repeat(73));
        assert_eq!(
            diagnostics(&input),
            vec![(4, "body-max-width", Severity::Error)],
            "{key}"
        );
    }
}

#[test]
fn custom_keys_anchor_mixed_blocks_case_insensitively() {
    let input = format!("feat: change\n\nprose\npRoJeCt-Id: {}\n", "x".repeat(73));
    assert_eq!(
        diagnostics(&input),
        vec![(4, "body-max-width", Severity::Error)]
    );
    let config =
        Config::parse(r#"{"version":1,"trailer":{"additional-known-keys":["Project-ID"]}}"#)
            .unwrap();
    let actual: Vec<_> = lint(&input, &config)
        .into_iter()
        .map(|d| (d.line, d.rule, d.severity))
        .collect();
    assert_eq!(actual, vec![(4, "section-separator", Severity::Error)]);
}

#[test]
fn breaking_explanation_and_blank_separated_trailer_are_distinct() {
    let input = format!(
        "feat: change\n\nBREAKING CHANGE:x\n{}\n\nRefs: {}\n",
        "x".repeat(73),
        "x".repeat(73)
    );
    assert_eq!(
        diagnostics(&input),
        vec![
            (3, "trailer-format", Severity::Error),
            (4, "body-max-width", Severity::Error),
        ]
    );
    assert_eq!(
        diagnostics("feat: change\n\nBREAKING CHANGE:\n"),
        vec![(3, "breaking-change-empty-explanation", Severity::Error)]
    );
}

#[test]
fn hyphenated_breaking_change_accepts_unindented_continuations() {
    let input = format!(
        "feat: change\n\nBREAKING-CHANGE: api\n {}\n",
        "x".repeat(73)
    );
    assert_eq!(
        diagnostics(&input),
        vec![(4, "body-max-width", Severity::Error)]
    );
    let input = format!("feat: change\n\nBREAKING-CHANGE: api\n{}\n", "x".repeat(73));
    assert_eq!(
        diagnostics(&input),
        vec![(4, "body-max-width", Severity::Error)]
    );
}

#[test]
fn filtered_crlf_retains_original_line_numbers_and_whitespace_diagnostics() {
    let input = format!(
        "# note\r\nfeat: change\r\n# removed\r\n \r\n{}\r\n\r\nRefs: ok\r\n",
        "あ".repeat(37)
    );
    let actual: Vec<_> = lint_filtered(&input, &Config::default(), "#", true, true)
        .into_iter()
        .map(|d| (d.line, d.rule, d.severity))
        .collect();
    assert_eq!(
        actual,
        vec![
            (4, "line-trailing-whitespace", Severity::Error),
            (5, "body-max-width", Severity::Error)
        ]
    );
    let lf = input.replace("\r\n", "\n");
    let lf_actual: Vec<_> = lint_filtered(&lf, &Config::default(), "#", true, true)
        .into_iter()
        .map(|d| (d.line, d.rule, d.severity))
        .collect();
    assert_eq!(lf_actual, actual);
}

#[test]
fn malformed_header_boundary_does_not_guess_breaking_heading() {
    assert_eq!(
        diagnostics("feat: change\nBREAKING CHANGE:x\n"),
        vec![(2, "section-separator", Severity::Error)]
    );
}

#[test]
fn generic_hash_footer_and_invalid_key_remain_body() {
    let input = format!(
        "feat: change\n\nRefs #{}\nBad--key: {}\n",
        "x".repeat(73),
        "x".repeat(73)
    );
    assert_eq!(
        diagnostics(&input),
        vec![
            (3, "body-max-width", Severity::Error),
            (4, "body-max-width", Severity::Error),
        ]
    );
}

#[test]
fn trailer_width_uses_configured_ambiguous_width_and_warning_severity() {
    let config = Config::parse(
        r#"{"version":1,"display-width":{"ambiguous-width":2},"rules":{"trailer-max-width":{"thresholds":[{"limit":8,"severity":"warning"},{"limit":12,"severity":"error"}]}}}"#,
    )
    .unwrap();
    let actual: Vec<_> = lint("feat: change\n\nRefs: “”\n", &config)
        .into_iter()
        .map(|d| (d.line, d.rule, d.severity))
        .collect();
    assert_eq!(actual, vec![(3, "trailer-max-width", Severity::Warning)]);
}

#[test]
fn malformed_breaking_heading_delimiters_are_recognized_at_paragraph_start() {
    let heading = "BREAKING CHANGE  : text";
    assert_eq!(
        diagnostics(&format!("feat: change\n\n{heading}\n")),
        vec![(3, "trailer-format", Severity::Error)],
        "{heading}"
    );
}

#[test]
fn blank_lines_and_continuations_follow_git_isspace() {
    // Unicode whitespace is not blank, so the Header-Body separator is missing.
    assert_eq!(
        diagnostics("feat: change\n\u{3000}\nbody\n")
            .iter()
            .filter(|d| d.1 == "section-separator")
            .count(),
        1
    );
    // A tab continues a Trailer value (the tab itself is reported by the
    // control-character rule), so no separator is demanded before it.
    let rules: Vec<_> = diagnostics("feat: change\n\nFoo: A\n\tmore\n")
        .into_iter()
        .map(|d| d.1)
        .collect();
    assert!(!rules.contains(&"section-separator"));
}

#[test]
fn breaking_change_hash_is_body_text() {
    assert!(diagnostics("feat: change\n\nBREAKING CHANGE #123\n").is_empty());
}

#[test]
fn body_width_covers_breaking_explanations_while_trailer_width_covers_trailer_lines() {
    let config = Config::parse(
        r#"{"version":1,"rules":{"body-max-width":{"thresholds":[{"limit":10,"severity":"error"}]},"trailer-max-width":{"thresholds":[{"limit":20,"severity":"warning"}]}}}"#,
    )
    .unwrap();
    let input = concat!(
        "feat: change\n\n",
        "BREAKING CHANGE: 12345678901\n",
        "12345678901\n",
        "Refs: 12345678901234567890\n",
        " 12345678901234567890\n",
        "(cherry picked from commit 123456789012345678901234567890)\n",
        " 123456789012345678901234567890\n",
        "Signed-off-by: 1234567890123456789012345\n",
        "BREAKING-CHANGE: 12345678901\n",
        "12345678901\n",
    );
    let actual: Vec<_> = lint(input, &config)
        .into_iter()
        .filter(|diagnostic| diagnostic.rule.ends_with("max-width"))
        .map(|diagnostic| (diagnostic.line, diagnostic.rule, diagnostic.severity))
        .collect();
    assert_eq!(
        actual,
        vec![
            (3, "body-max-width", Severity::Error),
            (4, "body-max-width", Severity::Error),
            (5, "trailer-max-width", Severity::Warning),
            (6, "trailer-max-width", Severity::Warning),
            (9, "trailer-max-width", Severity::Warning),
            (10, "body-max-width", Severity::Error),
            (11, "body-max-width", Severity::Error),
        ]
    );
}

#[test]
fn default_trailer_width_warns_only_above_100_display_columns_per_physical_line() {
    let input = format!(
        "feat: change\n\nRefs: {}\n {}\nRefs: {}\n",
        "あ".repeat(47),
        "あ".repeat(50),
        "あ".repeat(48)
    );
    let actual: Vec<_> = lint(&input, &Config::default())
        .into_iter()
        .filter(|diagnostic| diagnostic.rule == "trailer-max-width")
        .map(|diagnostic| (diagnostic.line, diagnostic.severity, diagnostic.message))
        .collect();
    assert_eq!(
        actual,
        vec![
            (
                4,
                Severity::Warning,
                "display width 101 exceeds 100".to_owned()
            ),
            (
                5,
                Severity::Warning,
                "display width 102 exceeds 100".to_owned()
            ),
        ]
    );

    let error_severity =
        Config::parse(r#"{"version":1,"rules":{"trailer-max-width":{"severity":"error"}}}"#)
            .unwrap();
    let diagnostics: Vec<_> = lint(&input, &error_severity)
        .into_iter()
        .filter(|diagnostic| diagnostic.rule == "trailer-max-width")
        .map(|diagnostic| (diagnostic.line, diagnostic.severity))
        .collect();
    assert_eq!(
        diagnostics,
        vec![(4, Severity::Error), (5, Severity::Error)]
    );
}

#[test]
fn disabling_a_width_rule_does_not_route_its_lines_to_the_other_rule() {
    let body_disabled = Config::parse(
        r#"{"version":1,"rules":{"body-max-width":{"enabled":false},"trailer-max-width":{"thresholds":[{"limit":1,"severity":"warning"}]}}}"#,
    )
    .unwrap();
    let breaking = lint(
        "feat: change\n\nBREAKING CHANGE: 123\n123\nRefs: 123\n",
        &body_disabled,
    );
    assert!(
        breaking
            .iter()
            .any(|diagnostic| diagnostic.rule == "trailer-max-width" && diagnostic.line == 5),
        "ordinary trailers still use their enabled width rule"
    );
    assert!(
        breaking
            .iter()
            .all(|diagnostic| diagnostic.rule != "body-max-width"),
        "breaking-change tokens and explanations do not fall back to trailer width"
    );

    let trailer_disabled = Config::parse(
        r#"{"version":1,"rules":{"body-max-width":{"thresholds":[{"limit":1,"severity":"error"}]},"trailer-max-width":{"enabled":false}}}"#,
    )
    .unwrap();
    let ordinary = lint(
        "feat: change\n\nprose 123\n\nRefs: 123\n 123\n",
        &trailer_disabled,
    );
    assert!(
        ordinary
            .iter()
            .any(|diagnostic| diagnostic.rule == "body-max-width" && diagnostic.line == 3),
        "unconsumed prose still uses its enabled width rule"
    );
    assert!(
        ordinary
            .iter()
            .all(|diagnostic| diagnostic.rule != "trailer-max-width"),
        "trailer starts and continuations do not fall back to body width"
    );
}

#[test]
fn cherry_pick_marker_and_owned_lines_skip_width_but_keep_other_diagnostics() {
    let marker = format!("(cherry picked from commit {}) ", "a".repeat(120));
    let owned = format!(" {}\t ", "b".repeat(120));
    let input = format!(
        "feat: change\n\nRefs: {}\n{marker}\n{owned}\nSigned-off-by: name\n",
        "r".repeat(100)
    );
    let diagnostics = lint(&input, &Config::default());
    assert!(
        diagnostics.iter().any(|diagnostic| {
            diagnostic.line == 3
                && diagnostic.rule == "trailer-max-width"
                && diagnostic.severity == Severity::Warning
        }),
        "ordinary trailer width remains checked"
    );
    assert!(
        diagnostics.iter().any(|diagnostic| {
            diagnostic.line == 5 && diagnostic.rule == "line-trailing-whitespace"
        }),
        "marker-owned lines retain whitespace checks"
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| { diagnostic.line == 5 && diagnostic.rule == "control-character" }),
        "marker-owned lines retain control-character checks"
    );
    assert!(
        diagnostics.iter().all(|diagnostic| {
            !diagnostic.rule.ends_with("max-width") || !matches!(diagnostic.line, 4 | 5)
        }),
        "marker and owned line are exempt from width checks"
    );
}

#[test]
fn empty_trailer_values_are_reported_unless_continued() {
    let rules = |input: &str| -> Vec<(usize, &'static str)> {
        diagnostics(input)
            .into_iter()
            .filter(|d| d.1 == "trailer-empty-value")
            .map(|d| (d.0, d.1))
            .collect()
    };
    assert_eq!(
        rules("feat: change\n\nRefs:\n"),
        vec![(3, "trailer-empty-value")]
    );
    assert_eq!(
        rules("feat: change\n\nRefs: \n"),
        vec![(3, "trailer-empty-value")]
    );
    assert_eq!(
        rules("feat: change\n\nSigned-off-by: A\nRefs:\n"),
        vec![(4, "trailer-empty-value")]
    );
    assert!(rules("feat: change\n\nRefs: #1\n").is_empty());
    assert!(rules("feat: change\n\nRefs:\n #1\n").is_empty());
    // Prose is not a Trailer, and a breaking-change heading is not an ordinary Trailer.
    assert!(rules("feat: change\n\nNote: x\nplain prose\nmore prose\nmore\n").is_empty());
    assert!(rules("feat: change\n\nBREAKING CHANGE:\n").is_empty());
}

#[test]
fn cherry_pick_line_anchors_recognition_without_being_a_trailer() {
    let pick = "(cherry picked from commit 0123456789abcdef0123456789abcdef01234567)";
    let rules = |input: &str| -> Vec<(usize, &'static str)> {
        diagnostics(input).into_iter().map(|d| (d.0, d.1)).collect()
    };
    // With the anchor, the unknown `Foo:` start is a Footer: the missing
    // separator is reported where prose precedes the first Trailer.
    assert_eq!(
        rules(&format!(
            "feat: change\n\nprose1\nprose2\nFoo: bar\n{pick}\n"
        )),
        vec![(5, "section-separator")]
    );
    // Without it, the paragraph has no known key and stays Body.
    assert!(rules("feat: change\n\nprose1\nprose2\nFoo: bar\nprose3\n").is_empty());
    // The line itself gets no Trailer diagnostics.
    assert!(rules(&format!("feat: change\n\n{pick}\n")).is_empty());
}
