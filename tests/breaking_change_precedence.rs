use commit_msg_lint::{
    config::{Config, Severity},
    lint::lint,
};

fn relevant(input: &str) -> Vec<(usize, &'static str, Severity)> {
    lint(input, &Config::default())
        .into_iter()
        .filter(|d| {
            matches!(
                d.rule,
                "breaking-change-empty-explanation" | "trailer-format" | "section-separator"
            )
        })
        .map(|d| (d.line, d.rule, d.severity))
        .collect()
}

#[test]
fn ordinary_trailer_precedence_applies_before_explanation_recognition() {
    for token in ["BREAKING CHANGE", "BREAKING-CHANGE"] {
        let accepted = format!("feat: change\n\n{token}:\nRefs:value\n");
        assert_eq!(
            relevant(&accepted),
            vec![
                (3, "breaking-change-empty-explanation", Severity::Error),
                (4, "trailer-format", Severity::Error),
            ],
            "{token}"
        );
        let rejected =
            format!("feat: change\n\n{token}:\n\u{3000}\n\u{3000}\n\u{3000}\nRefs:value\n");
        assert_eq!(relevant(&rejected), vec![], "{token}");
    }
}

#[test]
fn breaking_footer_and_explanation_are_counted_in_mixed_trailer_threshold() {
    for token in ["BREAKING CHANGE", "BREAKING-CHANGE"] {
        let accepted = format!("feat: change\n\n{token}: detail\none\ntwo\nRefs:value\n");
        assert_eq!(
            relevant(&accepted),
            vec![(6, "trailer-format", Severity::Error)],
            "{token}"
        );
        let rejected = format!("feat: change\n\n{token}: detail\none\ntwo\nthree\nRefs:value\n");
        assert_eq!(relevant(&rejected), vec![], "{token}");
    }
}

#[test]
fn general_footer_boundaries_can_start_a_sequence_or_end_an_explanation() {
    let input = "feat: change\n\nRefs #42\nBREAKING CHANGE:\nSee_Also #43\n";
    assert_eq!(
        relevant(input),
        vec![(4, "breaking-change-empty-explanation", Severity::Error)]
    );
    let prose = "feat: change\n\nordinary prose\nBREAKING CHANGE:\n";
    assert!(relevant(prose).is_empty());
}

#[test]
fn general_footer_values_can_continue_before_a_breaking_footer() {
    let config = Config::parse(
        r#"{"version":1,"rules":{"breaking-change-marker-style":{"policy":"require-bang"}}}"#,
    )
    .unwrap();
    for first in ["Refs #42", "Refs: 42"] {
        for continuation in [" continuation", "continuation"] {
            let input = format!("feat: change\n\n{first}\n{continuation}\nBREAKING CHANGE:\n");
            let diagnostics: Vec<_> = lint(&input, &config)
                .into_iter()
                .map(|d| (d.line, d.rule, d.severity))
                .collect();
            assert_eq!(
                diagnostics,
                vec![
                    (1, "breaking-change-marker-style", Severity::Warning),
                    (5, "breaking-change-empty-explanation", Severity::Error),
                ],
                "{first:?}, {continuation:?}"
            );
        }
    }
}

#[test]
fn malformed_breaking_footer_ends_the_previous_explanation() {
    let input = "feat: change\n\nBREAKING CHANGE:\nBREAKING-CHANGE:detail\n";
    assert_eq!(
        relevant(input),
        vec![
            (3, "breaking-change-empty-explanation", Severity::Error),
            (4, "trailer-format", Severity::Error),
        ]
    );
}
