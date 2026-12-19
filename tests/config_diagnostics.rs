use commit_msg_lint::config::Config;

#[test]
fn syntax_error_preserves_parser_range_and_message() {
    let input = r#"{"version":1,,}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(
        diagnostic.message,
        "Unexpected token in object on line 1 column 14"
    );
    assert_eq!(Config::parse(input).unwrap_err(), diagnostic.message);
    assert_eq!(&input[diagnostic.range.unwrap()], ",");
}

#[test]
fn unknown_rule_points_to_its_key_even_when_escaped() {
    let input = r#"{"version":1,"rules":{"unk\u006eown":{}}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(diagnostic.message, "unknown rule: unknown");
    assert_eq!(&input[diagnostic.range.unwrap()], r#""unk\u006eown""#);
}

#[test]
fn invalid_trailer_key_points_to_the_offending_list_entry() {
    let input = r#"{"version":1,"trailer":{"allowed-keys":["Good-Key","bad key"]}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(
        diagnostic.message,
        "trailer allowed-keys must contain only valid Trailer keys"
    );
    assert_eq!(&input[diagnostic.range.unwrap()], r#""bad key""#);
}

#[test]
fn missing_prerequisite_points_to_the_explicit_enabling_value() {
    let input = r#"{"version":1,"rules":{"scope-enum":{"enabled":true}}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(diagnostic.message, "scope-enum requires allowed-scopes");
    assert_eq!(&input[diagnostic.range.unwrap()], "true");
}

#[test]
fn conflicting_rule_settings_point_to_the_containing_object() {
    let input =
        r#"{"version":1,"rules":{"body-max-width":{"severity":"warning","thresholds":[]}}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(
        diagnostic.message,
        "body-max-width cannot specify both severity and thresholds"
    );
    assert_eq!(
        &input[diagnostic.range.unwrap()],
        r#"{"severity":"warning","thresholds":[]}"#
    );
}

#[test]
fn invalid_threshold_sequence_points_to_the_first_entry_that_breaks_order() {
    let input = r#"{"version":1,"rules":{"header-max-width":{"thresholds":[{"limit":10,"severity":"error"},{"limit":20,"severity":"warning"}]}}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(
        diagnostic.message,
        "header-max-width has invalid thresholds"
    );
    assert_eq!(
        &input[diagnostic.range.unwrap()],
        r#"{"limit":20,"severity":"warning"}"#
    );
}

#[test]
fn comments_without_a_document_produce_a_readable_diagnostic_without_a_location() {
    let input = "// just a comment";
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(diagnostic.message, Config::parse(input).unwrap_err());
    assert!(!diagnostic.message.is_empty());
    assert_eq!(diagnostic.range, None);
}

#[test]
fn unsupported_rule_setting_points_to_its_value() {
    let input = r#"{"version":1,"rules":{"type-case":{"policy":"any"}}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(diagnostic.message, "type-case does not support policy");
    assert_eq!(&input[diagnostic.range.unwrap()], r#""any""#);
}

#[test]
fn wrong_typed_value_preserves_the_deserializer_range() {
    let input = r#"{"version":1,"display-width":{"ambiguous-width":"wide"}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(
        diagnostic.message,
        "invalid type: string \"wide\", expected usize on line 1 column 49"
    );
    assert_eq!(Config::parse(input).unwrap_err(), diagnostic.message);
    assert_eq!(&input[diagnostic.range.unwrap()], r#""wide""#);
}

#[test]
fn empty_thresholds_point_to_the_list() {
    let input = r#"{"version":1,"rules":{"header-max-width":{"thresholds":[]}}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(
        diagnostic.message,
        "header-max-width has invalid thresholds"
    );
    assert_eq!(&input[diagnostic.range.unwrap()], "[]");
}

#[test]
fn explicit_trailer_rule_without_setting_points_to_enabled_value() {
    let input = r#"{"version":1,"rules":{"trailer-key-required":{"enabled":true}}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(
        diagnostic.message,
        "trailer-key-required requires trailer required-keys"
    );
    assert_eq!(&input[diagnostic.range.unwrap()], "true");
}

#[test]
fn first_error_follows_existing_validation_order() {
    let input =
        r#"{"version":2,"trailer":{"additional-known-keys":["bad key"]},"rules":{"unknown":{}}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(diagnostic.message, "version must be 1");
    assert_eq!(&input[diagnostic.range.unwrap()], "2");
}

#[test]
fn diagnostics_accept_comments_and_trailing_commas_on_valid_input() {
    let input =
        "{ // 日本語\n \"version\": 1, \"rules\": { \"type-case\": { \"enabled\": false, }, }, }";
    assert_eq!(
        Config::parse_diagnostic(input).unwrap(),
        Config::parse(input).unwrap()
    );
}

#[test]
fn reserved_trailer_key_points_to_the_reserved_entry() {
    let input = r#"{"version":1,"trailer":{"required-keys":["Refs","breaking-change"]}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(
        diagnostic.message,
        "trailer required-keys must not contain reserved key BREAKING-CHANGE"
    );
    assert_eq!(&input[diagnostic.range.unwrap()], r#""breaking-change""#);
}

#[test]
fn empty_type_list_points_to_the_list() {
    let input = r#"{"version":1,"conventional":{"types":[]}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(
        diagnostic.message,
        "types must not be empty when type-enum is enabled"
    );
    assert_eq!(&input[diagnostic.range.unwrap()], "[]");
}

#[test]
fn conflicting_conventional_settings_point_to_the_containing_object() {
    let input = r#"{"version":1,"conventional":{"scope-required":true,"allowed-scopes":[]}}"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(
        diagnostic.message,
        "scope-required cannot be combined with empty allowed-scopes"
    );
    assert_eq!(
        &input[diagnostic.range.unwrap()],
        r#"{"scope-required":true,"allowed-scopes":[]}"#
    );
}

#[test]
fn unterminated_document_retains_the_parser_reported_caret() {
    let input = r#"{"version":1,"#;
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(diagnostic.message, Config::parse(input).unwrap_err());
    assert_eq!(diagnostic.range, Some(input.len()..input.len()));
}

#[test]
fn invalid_version_points_to_its_value_after_unicode_and_comments() {
    let input = "{ /* 日本語 */ \"version\": 2, }";
    let diagnostic = Config::parse_diagnostic(input).unwrap_err();
    assert_eq!(diagnostic.message, "version must be 1");
    assert_eq!(&input[diagnostic.range.unwrap()], "2");
}
