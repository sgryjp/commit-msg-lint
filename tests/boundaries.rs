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
fn breaking_heading_explanation_does_not_turn_same_paragraph_refs_into_trailers() {
    let input = format!(
        "feat: change\n\nBREAKING CHANGE: new API\n{}\nRefs: {}\nSigned-off-by: name\n",
        "x".repeat(73),
        "x".repeat(73)
    );
    assert_eq!(
        diagnostics(&input),
        vec![
            (4, "body-max-width", Severity::Error),
            (5, "body-max-width", Severity::Error)
        ]
    );
}

#[test]
fn breaking_change_heading_uses_body_width_and_bare_phrase_remains_body() {
    let config = Config::parse(
        r#"{"version":1,"rules":{"body-max-width":{"thresholds":[{"limit":10,"severity":"error"}]},"footer-max-width":{"thresholds":[{"limit":100,"severity":"error"}]}}}"#,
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
fn breaking_change_headings_require_one_header_separator_and_check_each_delimiter() {
    assert_eq!(
        diagnostics("feat: change\n\n\nBREAKING CHANGE: detail\n"),
        vec![(3, "section-separator", Severity::Error)]
    );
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
fn breaking_heading_and_its_explanation_are_body() {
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
fn final_unknown_only_trailers_but_not_unknown_mixed_prose_use_footer_width() {
    let value = "x".repeat(73);
    let input = format!("feat: change\n\nUnknown: {value}\nOther: ok\n\n");
    assert_eq!(
        diagnostics(&input),
        vec![(3, "footer-max-width", Severity::Error)]
    );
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
                vec![
                    (6, "footer-max-width", Severity::Error),
                    (6, "section-separator", Severity::Error),
                ],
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
    assert_eq!(
        actual,
        vec![
            (4, "footer-max-width", Severity::Error),
            (4, "section-separator", Severity::Error)
        ]
    );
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
            (6, "footer-max-width", Severity::Error),
        ]
    );
    assert!(diagnostics("feat: change\n\nBREAKING CHANGE:\n").is_empty());
}

#[test]
fn hyphenated_breaking_change_uses_ordinary_continuations() {
    let input = format!(
        "feat: change\n\nBREAKING-CHANGE: api\n {}\n",
        "x".repeat(73)
    );
    assert_eq!(
        diagnostics(&input),
        vec![(4, "footer-max-width", Severity::Error)]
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
fn footer_width_uses_configured_ambiguous_width_and_warning_severity() {
    let config = Config::parse(
        r#"{"version":1,"display-width":{"ambiguous-width":2},"rules":{"footer-max-width":{"thresholds":[{"limit":8,"severity":"warning"},{"limit":12,"severity":"error"}]}}}"#,
    )
    .unwrap();
    let actual: Vec<_> = lint("feat: change\n\nRefs: “”\n", &config)
        .into_iter()
        .map(|d| (d.line, d.rule, d.severity))
        .collect();
    assert_eq!(actual, vec![(3, "footer-max-width", Severity::Warning)]);
}

#[test]
fn malformed_breaking_heading_delimiters_are_recognized_at_paragraph_start() {
    for heading in ["BREAKING CHANGE  : text"] {
        assert_eq!(
            diagnostics(&format!("feat: change\n\n{heading}\n")),
            vec![(3, "trailer-format", Severity::Error)],
            "{heading}"
        );
    }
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
