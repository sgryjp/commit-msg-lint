use commit_msg_lint::{
    config::{Config, Severity},
    lint::lint,
};

fn diagnostics(
    input: &str,
    config: &Config,
) -> Vec<(usize, &'static str, Severity, std::ops::Range<usize>)> {
    lint(input, config)
        .into_iter()
        .map(|d| (d.line, d.rule, d.severity, d.range))
        .collect()
}

#[test]
fn each_unconsumed_prose_to_ordinary_or_cherry_pick_boundary_is_reported() {
    let input = "feat: change\n\nRefs:value\nprose\n(cherry picked from commit abc)\nmore prose\nRefs:value\neven more\nSigned-off-by:name\n";
    let actual = diagnostics(input, &Config::default());
    let expected = [
        (3, "trailer-format", "Refs:value", false),
        (
            5,
            "section-separator",
            "(cherry picked from commit abc)",
            true,
        ),
        (7, "section-separator", "Refs:value", true),
        (7, "trailer-format", "Refs:value", false),
        (9, "section-separator", "Signed-off-by:name", true),
        (9, "trailer-format", "Signed-off-by:name", false),
    ];
    let lines: Vec<_> = input.split_inclusive('\n').collect();
    let mut offsets = Vec::new();
    let mut offset = 0;
    for line in &lines {
        offsets.push(offset);
        offset += line.len();
    }
    let expected: Vec<_> = expected
        .into_iter()
        .map(|(line, rule, text, empty)| {
            let start = offsets[line - 1];
            (
                line,
                rule,
                Severity::Error,
                start..start + if empty { 0 } else { text.len() },
            )
        })
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn malformed_first_trailer_after_prose_and_later_boundaries_are_each_reported() {
    let input = "feat: change\n\nprose\nRefs:value\nmore prose\n(cherry picked from commit abc)\n";
    let actual: Vec<_> = diagnostics(input, &Config::default())
        .into_iter()
        .map(|d| (d.0, d.1, d.2))
        .collect();
    assert_eq!(
        actual,
        vec![
            (4, "section-separator", Severity::Error),
            (4, "trailer-format", Severity::Error),
            (6, "section-separator", Severity::Error),
        ]
    );
}

#[test]
fn adjacent_items_and_consumed_values_do_not_need_a_separator() {
    for (input, format_lines) in [
        (
            "feat: change\n\nRefs:value\nSigned-off-by:name\n(cherry picked from commit abc)\nRefs:value\n",
            vec![3, 4, 6],
        ),
        (
            "feat: change\n\nRefs #42\ngeneral value\nRefs:value\n",
            vec![5],
        ),
        (
            "feat: change\n\nRefs #42\n\ngeneral value\nRefs:value\n",
            vec![6],
        ),
        (
            "feat: change\n\nRefs: value\ngeneral value\nRefs:value\n",
            vec![5],
        ),
        (
            "feat: change\n\nBREAKING CHANGE: explanation\nmore explanation\nRefs:value\n",
            vec![5],
        ),
        ("feat: change\n\nprose\n\nRefs:value\n", vec![5]),
    ] {
        let actual: Vec<_> = diagnostics(input, &Config::default())
            .into_iter()
            .map(|d| (d.0, d.1, d.2))
            .collect();
        let expected: Vec<_> = format_lines
            .into_iter()
            .map(|line| (line, "trailer-format", Severity::Error))
            .collect();
        assert_eq!(actual, expected, "{input:?}");
    }
}

#[test]
fn general_footer_values_cross_blanks_and_allow_later_tokens_and_breaking_footers() {
    let config = Config::parse(
        r#"{"version":1,"rules":{"breaking-change-marker-style":{"policy":"require-bang"}}}"#,
    )
    .unwrap();
    for first in ["Refs #42", "Refs: 42"] {
        for continuation in ["value", " value"] {
            let input = format!(
                "feat: change\n\n{first}\n\n{continuation}\nSee_Also #43\nmore value\nBREAKING CHANGE:\n"
            );
            let actual: Vec<_> = diagnostics(&input, &config)
                .into_iter()
                .map(|d| (d.0, d.1, d.2))
                .collect();
            assert_eq!(
                actual,
                vec![
                    (1, "breaking-change-marker-style", Severity::Warning),
                    (8, "breaking-change-empty-explanation", Severity::Error),
                ],
                "{input:?}"
            );
        }
    }
}

#[test]
fn ordinary_ownership_ends_general_values_and_arbitrary_prose_does_not_open_a_sequence() {
    let config = Config::parse(
        r#"{"version":1,"rules":{"breaking-change-marker-style":{"policy":"require-bang"}}}"#,
    )
    .unwrap();
    for input in [
        "feat: change\n\nplain prose\nSee_Also #43\nmore prose\nBREAKING CHANGE:\n",
        "feat: change\n\nRefs #42\n\nRefs:value\nprose\nBREAKING CHANGE:\n",
        "feat: change\n\nRefs #42\n\n(cherry picked from commit abc)\nprose\nBREAKING CHANGE:\n",
    ] {
        let actual = diagnostics(input, &config);
        assert!(
            !actual.iter().any(|d| matches!(
                d.1,
                "breaking-change-marker-style" | "breaking-change-empty-explanation"
            )),
            "{input:?}: {actual:?}"
        );
    }
}

#[test]
fn malformed_header_does_not_suppress_footer_local_checks() {
    let config = Config::parse(
        r#"{"version":1,"rules":{"breaking-change-marker-style":{"policy":"require-bang"}}}"#,
    )
    .unwrap();
    let input = "not a header\n\nRefs #42\n\nvalue\nSee_Also #43\nmore\nBREAKING CHANGE:\n";
    let actual: Vec<_> = diagnostics(input, &config)
        .into_iter()
        .map(|d| (d.0, d.1, d.2))
        .collect();
    assert_eq!(
        actual,
        vec![
            (1, "header-format", Severity::Error),
            (8, "breaking-change-empty-explanation", Severity::Error),
        ]
    );
}

#[test]
fn missing_header_separator_still_skips_footer_recognition() {
    let config = Config::parse(
        r#"{"version":1,"rules":{"breaking-change-marker-style":{"policy":"require-bang"}}}"#,
    )
    .unwrap();
    let input = "feat: change\nRefs:value\nprose\nBREAKING CHANGE:\n";
    let actual: Vec<_> = diagnostics(input, &config)
        .into_iter()
        .map(|d| (d.0, d.1, d.2))
        .collect();
    assert_eq!(actual, vec![(2, "section-separator", Severity::Error)]);
}
