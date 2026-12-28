use commit_msg_lint::{
    config::{Config, Severity, UrlExemption},
    lint::lint,
};

const URL: &str = "https://example.com/a/very/long/path?query=value#section";

fn config(mode: Option<&str>, body_limit: usize, trailer_limit: usize) -> Config {
    let mode = mode.map_or_else(String::new, |mode| {
        format!(r#", "display-width": {{"url-exemption":"{mode}"}}"#)
    });
    Config::parse(&format!(
        r#"{{"version":1{mode},"rules":{{"body-max-width":{{"thresholds":[{{"limit":{body_limit},"severity":"error"}}]}},"trailer-max-width":{{"thresholds":[{{"limit":{trailer_limit},"severity":"warning"}}]}}}}}}"#
    ))
    .unwrap()
}

fn diagnostics(input: &str, config: &Config) -> Vec<(usize, &'static str, Severity)> {
    lint(input, config)
        .into_iter()
        .map(|diagnostic| (diagnostic.line, diagnostic.rule, diagnostic.severity))
        .collect()
}

fn width_diagnostics(input: &str, config: &Config) -> Vec<(usize, &'static str, Severity)> {
    diagnostics(input, config)
        .into_iter()
        .filter(|(_, rule, _)| matches!(*rule, "body-max-width" | "trailer-max-width"))
        .collect()
}

fn body_message(line: &str) -> String {
    format!("feat: change\n\n{line}\n")
}

#[test]
fn omitted_url_exemption_defaults_to_uri_and_generated_defaults_include_it() {
    let config = Config::parse(r#"{"version":1}"#).unwrap();
    assert_eq!(config.url_exemption, UrlExemption::Uri);
    assert!(width_diagnostics(&body_message(URL), &config).is_empty());

    let defaults: serde_json::Value =
        serde_json::from_str(&Config::default_json().unwrap()).unwrap();
    assert_eq!(defaults["display-width"]["url-exemption"], "uri");
}

#[test]
fn complete_uris_are_exempt_on_body_trailer_and_breaking_change_explanation_lines() {
    let line_config = config(None, 12, 12);
    assert!(width_diagnostics(&body_message(URL), &line_config).is_empty());

    let trailer = format!("feat: change\n\nRefs: {URL}\n");
    assert!(width_diagnostics(&trailer, &line_config).is_empty());

    let continuation = format!("feat: change\n\nRefs: value\n  {URL}\n");
    assert!(width_diagnostics(&continuation, &line_config).is_empty());

    let explanation_config = config(None, 25, 12);
    let explanation = format!("feat: change\n\nBREAKING CHANGE: reason\n{URL}\n");
    assert!(width_diagnostics(&explanation, &explanation_config).is_empty());
}

#[test]
fn generic_prefix_and_one_outer_angle_pair_are_accepted_without_markdown_interpretation() {
    let config = config(Some("uri"), 12, 12);
    for line in [
        format!("[1]: {URL}"),
        format!("Issue-42: {URL}"),
        format!("  [Issue-42]: <{URL}> \t"),
        format!("  {URL}  "),
        format!("[label]: <{URL}>"),
        format!("BREAKING-CHANGE: {URL}"),
    ] {
        assert!(
            width_diagnostics(&body_message(&line), &config).is_empty(),
            "{line:?}"
        );
    }

    for line in [
        format!("[link]({URL})"),
        format!("({URL})"),
        format!("[{URL}]"),
        format!("[1]: <{URL}"),
        format!("[1]:\t{URL}"),
        format!("[1] : {URL}"),
        format!("[1]: prose {URL}"),
        format!("BREAKING CHANGE: {URL}"),
        format!("{URL} {URL}"),
    ] {
        assert_eq!(
            width_diagnostics(&body_message(&line), &config),
            vec![(3, "body-max-width", Severity::Error)],
            "{line:?}"
        );
    }
}

#[test]
fn uri_mode_rejects_raw_iri_while_iri_mode_accepts_unicode_and_unicode_whitespace() {
    let iri = "https://example.com/日本語/a/very/long/path";
    let uri_mode = config(None, 12, 12);
    let iri_mode = config(Some("iri"), 12, 12);
    assert_eq!(
        width_diagnostics(&body_message(iri), &uri_mode),
        vec![(3, "body-max-width", Severity::Error)]
    );
    assert!(width_diagnostics(&body_message(iri), &iri_mode).is_empty());

    let iri_trailer_config = config(Some("iri"), 25, 12);
    let iri_trailer = format!("feat: change\n\nRefs: {iri}\n");
    assert!(width_diagnostics(&iri_trailer, &iri_trailer_config).is_empty());
    let iri_continuation = format!("feat: change\n\nRefs: value\n {iri}\n");
    assert!(width_diagnostics(&iri_continuation, &iri_trailer_config).is_empty());
    let iri_explanation = format!("feat: change\n\nBREAKING CHANGE: reason\n{iri}\n");
    assert!(width_diagnostics(&iri_explanation, &iri_trailer_config).is_empty());

    let unicode_space_iri = "https://example.com/a　b/long/path";
    assert!(width_diagnostics(&body_message(unicode_space_iri), &iri_mode).is_empty());
    assert_eq!(
        width_diagnostics(&body_message(unicode_space_iri), &uri_mode),
        vec![(3, "body-max-width", Severity::Error)]
    );

    let trailing_unicode_space = body_message("https://example.com/long/path　 ");
    assert_eq!(
        diagnostics(&trailing_unicode_space, &iri_mode),
        vec![(3, "line-trailing-whitespace", Severity::Error)]
    );
    let ascii_before_unicode_space = body_message("https://example.com/long/path 　");
    assert!(
        width_diagnostics(&ascii_before_unicode_space, &iri_mode)
            .iter()
            .any(|(_, rule, _)| *rule == "body-max-width")
    );
}

#[test]
fn uri_parser_requires_a_supported_scheme_authority_nonempty_host_and_valid_syntax() {
    let config = config(None, 12, 12);
    for candidate in [
        "http:///a/very/long/path",
        "https://?query=a/very/long/path",
        "https:relative/a/very/long/path",
        "ftp://example.com/a/very/long/path",
        "https://example.com/%GG/a/very/long/path",
        "https://example.com/a/very/long/path#%GG",
        "https://example.com:bad/a/very/long/path",
        "https://user@:80/a/very/long/path",
        "https://[not-ip]/a/very/long/path",
    ] {
        assert!(
            width_diagnostics(&body_message(candidate), &config)
                .iter()
                .any(|(_, rule, _)| matches!(*rule, "body-max-width" | "trailer-max-width")),
            "{candidate}"
        );
    }
}

#[test]
fn valid_authorities_fragments_case_variants_and_uri_punctuation_are_preserved() {
    let config = config(None, 12, 12);
    for candidate in [
        "HTTP://example.com/a/very/long/path#fragment",
        "hTtPs://example.com/a/very/long/path?query=value#section",
        "https://[2001:db8::1]:999999/a/very/long/path",
        "https://user@example.com:/a/very/long/path",
        "https://example.com/a/very/long/path).",
        "https://example.com/a/very/long/path%20with%20encoded%20spaces",
    ] {
        assert!(
            width_diagnostics(&body_message(candidate), &config).is_empty(),
            "{candidate}"
        );
    }
}

#[test]
fn custom_thresholds_exempt_the_entire_qualifying_line_but_still_check_other_lines() {
    let config = Config::parse(
        r#"{"version":1,"rules":{"body-max-width":{"thresholds":[{"limit":10,"severity":"warning"},{"limit":20,"severity":"error"}]},"trailer-max-width":{"thresholds":[{"limit":10,"severity":"warning"},{"limit":20,"severity":"error"}]}}}"#,
    )
    .unwrap();
    let huge_prefix = format!("{}: https://e.co", "x".repeat(60));
    assert!(width_diagnostics(&body_message(&huge_prefix), &config).is_empty());

    let input = format!(
        "feat: change\n\n{}\n{}\n{}\n",
        "x".repeat(10),
        "x".repeat(11),
        "x".repeat(21)
    );
    assert_eq!(
        width_diagnostics(&input, &config),
        vec![
            (4, "body-max-width", Severity::Warning),
            (5, "body-max-width", Severity::Error)
        ]
    );
}

#[test]
fn header_width_is_not_exempt_and_none_only_disables_body_and_trailer_url_exemptions() {
    let header_config = Config::default();
    let header = format!("feat: {URL}");
    assert!(
        diagnostics(&header, &header_config)
            .iter()
            .any(|(_, rule, _)| *rule == "header-max-width")
    );

    let no_exemption = config(Some("none"), 12, 12);
    let input = body_message("https://example.com/a/very/long/path");
    assert_eq!(
        width_diagnostics(&input, &no_exemption),
        vec![(3, "body-max-width", Severity::Error)],
        "the trailer-start correction still classifies a bare URL as body text"
    );

    let trailer = format!("feat: change\n\nRefs: {URL}\n");
    assert_eq!(
        width_diagnostics(&trailer, &no_exemption),
        vec![(3, "trailer-max-width", Severity::Warning)]
    );
}

#[test]
fn exempt_lines_keep_independent_trailing_whitespace_and_trailer_key_diagnostics() {
    let body_config = config(None, 12, 12);
    let body = body_message(&format!("{URL} \t"));
    assert_eq!(
        diagnostics(&body, &body_config),
        vec![
            (3, "control-character", Severity::Error),
            (3, "line-trailing-whitespace", Severity::Error)
        ]
    );

    let trailer_config = Config::parse(
        r#"{"version":1,"trailer":{"allowed-keys":["Other"]},"rules":{"body-max-width":{"thresholds":[{"limit":12,"severity":"error"}]},"trailer-max-width":{"thresholds":[{"limit":12,"severity":"warning"}]}}}"#,
    )
    .unwrap();
    let trailer = format!("feat: change\n\nRefs: {URL} \t\n");
    assert_eq!(
        diagnostics(&trailer, &trailer_config),
        vec![
            (3, "control-character", Severity::Error),
            (3, "line-trailing-whitespace", Severity::Error),
            (3, "trailer-key-enum", Severity::Warning)
        ]
    );
}
