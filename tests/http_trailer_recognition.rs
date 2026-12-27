use commit_msg_lint::{
    config::{Config, Severity},
    lint::lint,
};

fn narrow_width_config() -> Config {
    Config::parse(
        r#"{"version":1,"display-width":{"url-exemption":"none"},"rules":{"body-max-width":{"thresholds":[{"limit":5,"severity":"error"}]},"trailer-max-width":{"thresholds":[{"limit":5,"severity":"warning"}]}}}"#,
    )
    .unwrap()
}

fn no_url_exemption_config() -> Config {
    Config::parse(r#"{"version":1,"display-width":{"url-exemption":"none"}}"#).unwrap()
}

fn diagnostics(input: &str, config: &Config) -> Vec<(usize, &'static str, Severity)> {
    lint(input, config)
        .into_iter()
        .map(|diagnostic| (diagnostic.line, diagnostic.rule, diagnostic.severity))
        .collect()
}

#[test]
fn http_and_https_prefixes_are_body_text_even_when_incomplete_or_mixed_case() {
    let config = narrow_width_config();
    for line in [
        "http://example.com",
        "HTTP://example.com",
        "hTtP://example.com",
        "https://example.com",
        "HTTPS://example.com",
        "hTtPs://example.com",
        "https://",
    ] {
        let input = format!("feat: change\n\n{line}\n");
        assert_eq!(
            diagnostics(&input, &config),
            vec![(3, "body-max-width", Severity::Error)],
            "{line}"
        );
    }
}

#[test]
fn colon_without_the_url_prefix_remains_a_trailer_start() {
    let config = narrow_width_config();
    for line in ["https: value", "https: //example"] {
        let input = format!("feat: change\n\n{line}\n");
        assert_eq!(
            diagnostics(&input, &config),
            vec![(3, "trailer-max-width", Severity::Warning)],
            "{line}"
        );
    }
}

#[test]
fn indented_http_lines_remain_trailer_continuations() {
    let config = narrow_width_config();
    let input = "feat: change\n\nRefs: value\n https://example.com\n";
    assert_eq!(
        diagnostics(input, &config),
        vec![
            (3, "trailer-max-width", Severity::Warning),
            (4, "trailer-max-width", Severity::Warning),
        ]
    );
}

#[test]
fn url_prose_does_not_own_a_mixed_block_but_adjacent_invalid_trailers_remain_recognized() {
    let url = format!("HTTPS://{}", "x".repeat(73));
    let input = format!("feat: change\n\n{url}\nCustom:value\nSigned-off-by:name\n");
    assert_eq!(
        diagnostics(&input, &no_url_exemption_config()),
        vec![
            (3, "body-max-width", Severity::Error),
            (4, "section-separator", Severity::Error),
            (4, "trailer-format", Severity::Error),
            (5, "trailer-format", Severity::Error),
        ]
    );
}

#[test]
fn url_in_breaking_change_explanation_keeps_body_width_and_later_trailer_width() {
    let explanation = "x".repeat(80);
    let trailer_value = "x".repeat(101);
    let input = format!(
        "feat!: change\n\nBREAKING CHANGE: reason\nhttps://\n{explanation}\n\nRefs: {trailer_value}\n"
    );
    assert_eq!(
        diagnostics(&input, &no_url_exemption_config()),
        vec![
            (5, "body-max-width", Severity::Error),
            (7, "trailer-max-width", Severity::Warning),
        ]
    );
}

#[test]
fn url_prose_remains_in_a_breaking_change_explanation_before_invalid_trailers() {
    let input = "feat: change\n\nBREAKING CHANGE:\nhttps://\nCustom:value\nSigned-off-by:name\n";
    let actual: Vec<_> = diagnostics(input, &no_url_exemption_config())
        .into_iter()
        .filter(|(_, rule, _)| {
            matches!(
                *rule,
                "breaking-change-empty-explanation" | "section-separator" | "trailer-format"
            )
        })
        .collect();
    assert_eq!(
        actual,
        vec![
            (5, "trailer-format", Severity::Error),
            (6, "trailer-format", Severity::Error),
        ]
    );
}
