use commit_msg_lint::{
    config::Config,
    lint::{lint, lint_filtered},
};

#[test]
fn invalid_type_marks_the_whole_type_once() {
    let diagnostics = lint("FeAt: message", &Config::default());
    let matches: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.rule == "type-case")
        .collect();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].range, 0..4);
}

#[test]
fn disjoint_whitespace_and_controls_are_reported_at_their_source_ranges() {
    let input = " feat: ok \n\nbody\u{7}x\u{202e} \t";
    let diagnostics = lint(input, &Config::default());
    let ranges = |rule| {
        diagnostics
            .iter()
            .filter(|d| d.rule == rule)
            .map(|d| d.range.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(ranges("header-trim"), vec![0..1, 9..10]);
    assert_eq!(ranges("control-character"), vec![16..17, 18..21, 22..23]);
    assert_eq!(ranges("line-trailing-whitespace"), vec![21..23]);
}

#[test]
fn separators_mark_the_insertion_point_or_first_excess_empty_line() {
    for (input, range) in [
        ("feat: ok\nbody", 9..9),
        ("feat: ok\n\n\nbody", 10..10),
        ("feat: ok\n\nbody\nSigned-off-by: x", 15..15),
    ] {
        let diagnostics = lint(input, &Config::default());
        assert_eq!(
            diagnostics
                .iter()
                .find(|d| d.rule == "section-separator")
                .unwrap()
                .range,
            range,
            "{input:?}"
        );
    }
}

#[test]
fn width_range_starts_at_the_grapheme_crossing_the_highest_threshold() {
    let mut config = Config::default();
    config.rules.get_mut("header-max-width").unwrap().thresholds = vec![
        commit_msg_lint::config::Threshold {
            limit: 8,
            severity: commit_msg_lint::config::Severity::Warning,
        },
        commit_msg_lint::config::Threshold {
            limit: 10,
            severity: commit_msg_lint::config::Severity::Error,
        },
    ];
    let diagnostics = lint("feat: abc👩‍💻z", &config);
    let d = diagnostics
        .iter()
        .find(|d| d.rule == "header-max-width")
        .unwrap();
    assert_eq!(d.range, 9..21);
    assert_eq!(d.severity, commit_msg_lint::config::Severity::Error);
}

#[test]
fn display_width_ranges_respect_ambiguous_width_and_grapheme_boundaries() {
    use commit_msg_lint::config::{Severity, Threshold};
    let mut config = Config::default();
    config.rules.get_mut("header-max-width").unwrap().thresholds = vec![Threshold {
        limit: 7,
        severity: Severity::Warning,
    }];
    let input = "feat: ·e\u{301}日";
    let d = lint(input, &config)
        .into_iter()
        .find(|d| d.rule == "header-max-width")
        .unwrap();
    assert_eq!((d.range, d.severity), (8..14, Severity::Warning));
    config.ambiguous_width = 2;
    let d = lint(input, &config)
        .into_iter()
        .find(|d| d.rule == "header-max-width")
        .unwrap();
    assert_eq!((d.range, d.severity), (6..14, Severity::Warning));
}

#[test]
fn decreasing_prefix_width_falls_back_to_the_complete_line() {
    use commit_msg_lint::config::{Severity, Threshold};
    let mut config = Config::default();
    config.rules.get_mut("header-max-width").unwrap().thresholds = vec![Threshold {
        limit: 6,
        severity: Severity::Warning,
    }];
    let input = "feat: ⵏ⵿ⴾx";
    let d = lint(input, &config)
        .into_iter()
        .find(|d| d.rule == "header-max-width")
        .unwrap();
    assert_eq!(d.range, 0..16);
}

#[test]
fn width_ranges_match_prefix_measurements_for_context_sensitive_unicode() {
    use commit_msg_lint::config::{Severity, Threshold};
    use unicode_segmentation::UnicodeSegmentation;
    use unicode_width::UnicodeWidthStr;

    let parts = ["a", "1", "日", "·", "ⵏ⵿", "ⴾ", "ل", "ا", "👩‍💻", "=\u{338}"];
    for cjk in [false, true] {
        let measure = |s: &str| if cjk { s.width_cjk() } else { s.width() };
        let mut config = Config {
            ambiguous_width: if cjk { 2 } else { 1 },
            ..Config::default()
        };
        for a in parts {
            for b in parts {
                for c in parts {
                    let input = format!("feat: {a}{b}{c}");
                    for limit in [6, 7, 8, 10] {
                        config.rules.get_mut("header-max-width").unwrap().thresholds =
                            vec![Threshold {
                                limit,
                                severity: Severity::Warning,
                            }];
                        let actual = lint(&input, &config)
                            .into_iter()
                            .find(|d| d.rule == "header-max-width");
                        if measure(&input) <= limit {
                            assert!(actual.is_none(), "{input:?}, cjk={cjk}, limit={limit}");
                            continue;
                        }
                        let mut previous = 0;
                        let mut boundary = None;
                        let mut reliable = true;
                        for (start, cluster) in input.grapheme_indices(true) {
                            let current = measure(&input[..start + cluster.len()]);
                            reliable &= current >= previous;
                            if current > limit && boundary.is_none() {
                                boundary = Some(start);
                            }
                            previous = current;
                        }
                        let start = if reliable { boundary.unwrap() } else { 0 };
                        let d = actual.unwrap();
                        assert_eq!(
                            d.range,
                            start..input.len(),
                            "{input:?}, cjk={cjk}, limit={limit}"
                        );
                        assert_eq!(d.severity, Severity::Warning);
                        assert_eq!(
                            d.message,
                            format!("display width {} exceeds {limit}", measure(&input))
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn long_japanese_ranges_match_independent_full_prefix_measurements() {
    use commit_msg_lint::config::{Severity, Threshold};
    use unicode_segmentation::UnicodeSegmentation;
    use unicode_width::UnicodeWidthStr;

    let inputs = [
        format!("feat: {}", "日".repeat(85)),
        format!("feat: {}", "あア日本語".repeat(200)),
        format!("feat: ⵏ⵿{}ⴾ👩‍💻か\u{3099}日\u{fe0f}x", "日".repeat(120)),
        format!("feat: {}ⵏ⵿ⴾx", "あ".repeat(120)),
        format!("feat: {}", "か\u{3099}カ\u{3099}日\u{e0100}".repeat(100)),
        format!(
            "feat: ={}\u{338} ل{}ا",
            "ぁゖァヺ一鿿".repeat(30),
            "日".repeat(90)
        ),
    ];
    for cjk in [false, true] {
        let measure = |s: &str| if cjk { s.width_cjk() } else { s.width() };
        let mut config = Config {
            ambiguous_width: if cjk { 2 } else { 1 },
            ..Config::default()
        };
        for input in &inputs {
            for limit in [6, 50, 72, 173] {
                config.rules.get_mut("header-max-width").unwrap().thresholds = vec![Threshold {
                    limit,
                    severity: Severity::Warning,
                }];
                let mut previous = 0;
                let mut boundary = None;
                let mut reliable = true;
                for (start, cluster) in input.grapheme_indices(true) {
                    let current = measure(&input[..start + cluster.len()]);
                    reliable &= current >= previous;
                    if current > limit && boundary.is_none() {
                        boundary = Some(start);
                    }
                    previous = current;
                }
                let d = lint(input, &config)
                    .into_iter()
                    .find(|d| d.rule == "header-max-width")
                    .unwrap();
                let start = if reliable { boundary.unwrap() } else { 0 };
                assert_eq!(
                    d.range,
                    start..input.len(),
                    "cjk={cjk}, limit={limit}, input={input:?}"
                );
                assert_eq!(
                    d.message,
                    format!("display width {} exceeds {limit}", measure(input))
                );
                assert_eq!(d.severity, Severity::Warning);
            }
        }
    }
}

#[test]
fn long_lines_keep_exact_ascii_and_reset_boundaries_and_fall_back_for_unbounded_context() {
    use commit_msg_lint::config::{Severity, Threshold};
    let mut config = Config::default();
    config.rules.get_mut("header-max-width").unwrap().thresholds = vec![Threshold {
        limit: 50,
        severity: Severity::Warning,
    }];
    let range = |input: &str| {
        lint(input, &config)
            .into_iter()
            .find(|d| d.rule == "header-max-width")
            .unwrap()
            .range
    };

    let ascii = format!("feat: {}", "1".repeat(100_000));
    assert_eq!(range(&ascii), 50..ascii.len());
    let mixed = format!("feat: {}👩‍💻", "a".repeat(100_000));
    assert_eq!(range(&mixed), 50..mixed.len());
    let japanese = format!("feat: {}", "日".repeat(100_000));
    assert_eq!(range(&japanese), 72..japanese.len());
    let no_resets = format!("feat: {}", "·".repeat(100_000));
    assert_eq!(range(&no_resets), 0..no_resets.len());
    let long_cluster = format!("feat: a{}x", "\u{301}".repeat(100_000));
    // Use a lower threshold so that the line emits a width diagnostic.
    let mut low = Config::default();
    low.rules.get_mut("header-max-width").unwrap().thresholds = vec![Threshold {
        limit: 6,
        severity: Severity::Warning,
    }];
    let d = lint(&long_cluster, &low)
        .into_iter()
        .find(|d| d.rule == "header-max-width")
        .unwrap();
    assert_eq!(d.range, 0..long_cluster.len());

    // A decrease after the crossing must still invalidate the range.
    let decreasing = format!("feat: {}ⵏ⵿ⴾx", "a".repeat(200));
    assert_eq!(range(&decreasing), 0..decreasing.len());
}

#[test]
fn filtering_preserves_original_byte_offsets_and_crlf_boundaries() {
    let input = "# 日本\r\nFeat: ok.\r\n# skip\r\n\r\nbody \r\n";
    let diagnostics = lint_filtered(input, &Config::default(), "#", true, false);
    for (rule, range, line) in [
        ("type-case", 10..14, 2),
        ("subject-full-stop", 18..19, 2),
        ("line-trailing-whitespace", 35..36, 5),
    ] {
        let d = diagnostics.iter().find(|d| d.rule == rule).unwrap();
        assert_eq!((d.range.clone(), d.line), (range, line), "{rule}");
    }
}

#[test]
fn all_filtered_and_empty_inputs_mark_the_start() {
    for diagnostics in [
        lint("", &Config::default()),
        lint_filtered("# 日本\n", &Config::default(), "#", true, true),
    ] {
        let d = diagnostics
            .iter()
            .find(|d| d.rule == "header-format")
            .unwrap();
        assert_eq!(d.range, 0..0);
    }
}

#[test]
fn unknown_header_and_trailer_causes_mark_complete_lines() {
    let diagnostics = lint("not a header\n\nRefs:#123", &Config::default());
    for (rule, range) in [("header-format", 0..12), ("trailer-format", 14..23)] {
        assert_eq!(
            diagnostics.iter().find(|d| d.rule == rule).unwrap().range,
            range
        );
    }
}

#[test]
fn body_and_trailer_widths_mark_over_limit_text_without_crlf() {
    use commit_msg_lint::config::{Severity, Threshold};
    let mut config = Config::default();
    for rule in ["body-max-width", "trailer-max-width"] {
        config.rules.get_mut(rule).unwrap().thresholds = vec![Threshold {
            limit: 5,
            severity: Severity::Error,
        }];
    }
    let input = "feat: ok\r\n\r\nabc日本\r\n\r\nRefs: 日本\r\n";
    let diagnostics = lint(input, &config);
    for (rule, range) in [("body-max-width", 18..21), ("trailer-max-width", 30..37)] {
        assert_eq!(
            diagnostics.iter().find(|d| d.rule == rule).unwrap().range,
            range,
            "{rule}"
        );
    }
}

#[test]
fn header_components_and_missing_content_have_specific_ranges() {
    let mut config = Config::default();
    config.rules.get_mut("scope-required").unwrap().enabled = true;
    config.rules.get_mut("scope-enum").unwrap().enabled = true;
    config.allowed_scopes = Some(vec!["cli".into()]);
    for (input, rule, range) in [
        ("wat: hello", "type-enum", 0..3),
        ("feat: ", "scope-required", 4..4),
        ("feat!: ", "subject-empty", 7..7),
        ("feat(日本): hello.", "scope-enum", 5..11),
        ("feat(日本): hello.", "subject-full-stop", 19..20),
    ] {
        let diagnostics = lint(input, &config);
        assert_eq!(
            diagnostics.iter().find(|d| d.rule == rule).unwrap().range,
            range,
            "{rule}"
        );
    }
}
