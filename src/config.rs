use std::collections::BTreeMap;
use std::fmt;

use jsonc_parser::common::Ranged;
use jsonc_parser::{ParseOptions, parse_to_ast, parse_to_serde_value};
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Serialize};

pub const CONFIG_SCHEMA_URL: &str =
    "https://sgryjp.github.io/commit-msg-lint/commit-msg-lint.schema.json";

const JSONC_OPTIONS: ParseOptions = ParseOptions {
    allow_comments: true,
    allow_loose_object_property_names: false,
    allow_trailing_commas: true,
    allow_missing_commas: false,
    allow_single_quoted_strings: false,
    allow_hexadecimal_numbers: false,
    allow_unary_plus_numbers: false,
    allow_bare_decimal_point_numbers: false,
    allow_non_finite_numbers: false,
    allow_extended_string_escapes: false,
};

fn deserialize_non_null_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

fn deserialize_unique_rule_map<'de, D>(
    deserializer: D,
) -> Result<BTreeMap<String, RawRule>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct UniqueRuleMapVisitor;

    impl<'de> Visitor<'de> for UniqueRuleMapVisitor {
        type Value = BTreeMap<String, RawRule>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a map without duplicate keys")
        }

        fn visit_map<A>(self, mut access: A) -> Result<Self::Value, A::Error>
        where
            A: MapAccess<'de>,
        {
            let mut rules = BTreeMap::new();
            while let Some((key, rule)) = access.next_entry()? {
                if rules.insert(key, rule).is_some() {
                    return Err(de::Error::custom("duplicate map key"));
                }
            }
            Ok(rules)
        }
    }

    deserializer.deserialize_map(UniqueRuleMapVisitor)
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Warning,
    Error,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Warning => f.write_str("warning"),
            Self::Error => f.write_str("error"),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Threshold {
    pub limit: usize,
    pub severity: Severity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RuleKind {
    Standard,
    Scope,
    TrailerPolicy,
    HeaderWidth,
    LineWidth,
    TrailerWidth,
}

impl RuleKind {
    pub(crate) fn supports_severity(self) -> bool {
        match self {
            Self::Standard
            | Self::Scope
            | Self::TrailerPolicy
            | Self::LineWidth
            | Self::TrailerWidth => true,
            Self::HeaderWidth => false,
        }
    }

    pub(crate) fn supports_thresholds(self) -> bool {
        match self {
            Self::HeaderWidth | Self::LineWidth | Self::TrailerWidth => true,
            Self::Standard | Self::Scope | Self::TrailerPolicy => false,
        }
    }

    fn default_thresholds(self) -> &'static [Threshold] {
        match self {
            Self::HeaderWidth => &[
                Threshold {
                    limit: 50,
                    severity: Severity::Warning,
                },
                Threshold {
                    limit: 72,
                    severity: Severity::Error,
                },
            ],
            Self::LineWidth => &[Threshold {
                limit: 72,
                severity: Severity::Error,
            }],
            Self::TrailerWidth => &[Threshold {
                limit: 100,
                severity: Severity::Warning,
            }],
            Self::Standard | Self::Scope | Self::TrailerPolicy => &[],
        }
    }
}

pub(crate) struct RuleMetadata {
    pub(crate) id: &'static str,
    pub(crate) kind: RuleKind,
    pub(crate) description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TrailerPolicySetting {
    AllowedKeys,
    RequiredKeys,
    KeyCase,
}

impl TrailerPolicySetting {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::AllowedKeys => "allowed-keys",
            Self::RequiredKeys => "required-keys",
            Self::KeyCase => "key-case",
        }
    }

    fn is_configured(self, config: &Config) -> bool {
        match self {
            Self::AllowedKeys => config.trailer_allowed_keys.is_some(),
            Self::RequiredKeys => config.trailer_required_keys.is_some(),
            Self::KeyCase => config.trailer_key_case.is_some(),
        }
    }
}

pub(crate) struct TrailerPolicyMetadata {
    pub(crate) rule_id: &'static str,
    pub(crate) setting: TrailerPolicySetting,
    pub(crate) default_severity: Severity,
}

pub(crate) const TRAILER_POLICY_METADATA: &[TrailerPolicyMetadata] = &[
    TrailerPolicyMetadata {
        rule_id: "trailer-key-enum",
        setting: TrailerPolicySetting::AllowedKeys,
        default_severity: Severity::Warning,
    },
    TrailerPolicyMetadata {
        rule_id: "trailer-key-required",
        setting: TrailerPolicySetting::RequiredKeys,
        default_severity: Severity::Error,
    },
    TrailerPolicyMetadata {
        rule_id: "trailer-key-case",
        setting: TrailerPolicySetting::KeyCase,
        default_severity: Severity::Warning,
    },
];

pub(crate) fn trailer_policy_metadata(rule_id: &str) -> Option<&'static TrailerPolicyMetadata> {
    TRAILER_POLICY_METADATA
        .iter()
        .find(|metadata| metadata.rule_id == rule_id)
}

// Preserve the public Rule ID list without maintaining a second copy of the IDs.
macro_rules! define_rules {
    ($($id:literal => $kind:ident, $description:literal);+ $(;)?) => {
        pub const RULES: &[&str] = &[$($id),+];
        pub(crate) const RULE_METADATA: &[RuleMetadata] = &[
            $(RuleMetadata { id: $id, kind: RuleKind::$kind, description: $description }),+
        ];
    };
}

define_rules! {
    "header-format" => Standard, "Checks Header syntax: Type, optional Scope and !, and the colon-space separator.";
    "type-enum" => Standard, "Checks that the Type is in the allowed types list, ignoring ASCII case.";
    "type-case" => Standard, "Checks that the Type contains no uppercase ASCII letters.";
    "scope-required" => Scope, "Checks that a Scope is present.";
    "scope-enum" => Scope, "Checks that a present Scope matches an entry in allowed-scopes.";
    "subject-empty" => Standard, "Checks that the Subject is not empty.";
    "header-trim" => Standard, "Checks that the Header has no leading or trailing whitespace.";
    "subject-full-stop" => Standard, "Checks that the Subject does not end in a period.";
    "header-max-width" => HeaderWidth, "Checks Header width in Display Columns.";
    "section-separator" => Standard, "Checks Header, Body, and Footer blank-line boundaries.";
    "body-max-width" => LineWidth, "Checks the width of each Body line in Display Columns.";
    "trailer-max-width" => TrailerWidth, "Checks the width of each Trailer line in Display Columns.";
    "trailer-format" => Standard, "Checks separators on recognized Trailer starts and breaking-change footers (BREAKING CHANGE and BREAKING-CHANGE).";
    "trailer-empty-value" => Standard, "Checks that each recognized Trailer has a nonempty value.";
    "breaking-change-marker-style" => Standard, "Checks the combination of breaking-change markers.";
    "breaking-change-token-style" => Standard, "Checks the spelling of breaking-change footer tokens.";
    "breaking-change-empty-explanation" => Standard, "Checks that each breaking-change footer has an explanation.";
    "trailer-key-enum" => TrailerPolicy, "Checks that recognized trailer keys are permitted.";
    "trailer-key-required" => TrailerPolicy, "Checks that required trailer keys are present.";
    "trailer-key-case" => TrailerPolicy, "Checks the case of recognized trailer keys.";
    "line-trailing-whitespace" => Standard, "Checks that Body and Footer lines have no trailing whitespace.";
    "control-character" => Standard, "Checks lines for forbidden control or bidirectional characters.";
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub enabled: bool,
    pub severity: Severity,
    pub thresholds: Vec<Threshold>,
}

/// A nonempty, validated regex-lite pattern for matching a Header.
#[derive(Clone, Debug)]
pub struct HeaderPattern(regex_lite::Regex);

impl HeaderPattern {
    pub fn new(pattern: &str) -> Result<Self, String> {
        if pattern.is_empty() {
            return Err("ignore header-patterns must not contain an empty pattern".into());
        }
        regex_lite::Regex::new(pattern)
            .map(Self)
            .map_err(|error| format!("invalid ignore header-pattern {pattern:?}: {error}"))
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub(crate) fn is_match(&self, header: &str) -> bool {
        self.0.is_match(header)
    }
}

impl PartialEq for HeaderPattern {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}
impl Eq for HeaderPattern {}

impl Serialize for HeaderPattern {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for HeaderPattern {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let pattern = String::deserialize(deserializer)?;
        Self::new(&pattern).map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Ignore {
    pub merge: bool,
    pub revert: bool,
    pub autosquash: bool,
    pub header_patterns: Vec<HeaderPattern>,
}

impl Default for Ignore {
    fn default() -> Self {
        Self {
            merge: true,
            revert: true,
            autosquash: true,
            header_patterns: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UrlExemption {
    #[default]
    Uri,
    Iri,
    None,
}

impl<'de> Deserialize<'de> for UrlExemption {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "uri" => Ok(Self::Uri),
            "iri" => Ok(Self::Iri),
            "none" => Ok(Self::None),
            _ => Err(de::Error::unknown_variant(&value, &["uri", "iri", "none"])),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TrailerKeyCase {
    SentenceKebabCase,
    KebabCase,
    PascalKebabCase,
}

impl fmt::Display for TrailerKeyCase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SentenceKebabCase => "sentence-kebab-case",
            Self::KebabCase => "kebab-case",
            Self::PascalKebabCase => "pascal-kebab-case",
        })
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BreakingChangeMarkerPolicy {
    #[default]
    Any,
    RequireBang,
    RequireFooter,
    RequireBoth,
    FooterOnly,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BreakingChangeTokenStyle {
    #[default]
    Any,
    SpaceOnly,
    HyphenOnly,
}

pub(crate) fn default_rule_severity(id: &str) -> Severity {
    trailer_policy_metadata(id).map_or_else(
        || match id {
            "breaking-change-marker-style"
            | "breaking-change-token-style"
            | "trailer-max-width" => Severity::Warning,
            _ => Severity::Error,
        },
        |policy| policy.default_severity,
    )
}

/// The first error found while parsing or validating a configuration.
#[derive(Debug, PartialEq, Eq)]
pub struct ConfigDiagnostic {
    pub message: String,
    /// UTF-8 byte range in the configuration source, when available.
    pub range: Option<std::ops::Range<usize>>,
}

enum SourcePart<'a> {
    Property(&'a str),
    Index(usize),
    Key(&'a str),
}

fn semantic_diagnostic(
    input: &str,
    message: impl Into<String>,
    path: &[SourcePart<'_>],
) -> ConfigDiagnostic {
    let range = (|| {
        let ast = parse_to_ast(input, &Default::default(), &JSONC_OPTIONS).ok()?;
        let mut value = ast.value.as_ref()?;
        for part in path {
            match part {
                SourcePart::Property(name) => value = &value.as_object()?.get(name)?.value,
                SourcePart::Index(index) => value = value.as_array()?.elements.get(*index)?,
                SourcePart::Key(name) => {
                    let range = value.as_object()?.get(name)?.name.range();
                    return Some(range.start..range.end);
                }
            }
        }
        let range = value.range();
        Some(range.start..range.end)
    })();
    ConfigDiagnostic {
        message: message.into(),
        range,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub types: Vec<String>,
    pub allowed_scopes: Option<Vec<String>>,
    pub ambiguous_width: usize,
    pub url_exemption: UrlExemption,
    pub ignore: Ignore,
    pub trailer_known_keys: Vec<String>,
    pub trailer_allowed_keys: Option<Vec<String>>,
    pub trailer_required_keys: Option<Vec<String>>,
    pub trailer_key_case: Option<TrailerKeyCase>,
    pub breaking_change_marker_policy: BreakingChangeMarkerPolicy,
    pub breaking_change_token_style: BreakingChangeTokenStyle,
    pub rules: BTreeMap<String, Rule>,
}

impl Default for Config {
    fn default() -> Self {
        let rules = RULE_METADATA
            .iter()
            .map(|metadata| {
                (
                    metadata.id.to_string(),
                    Rule {
                        enabled: !matches!(
                            metadata.kind,
                            RuleKind::Scope | RuleKind::TrailerPolicy
                        ),
                        severity: default_rule_severity(metadata.id),
                        thresholds: metadata.kind.default_thresholds().to_vec(),
                    },
                )
            })
            .collect();
        Self {
            types: [
                "build", "chore", "ci", "docs", "feat", "fix", "perf", "refactor", "revert",
                "style", "test",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
            allowed_scopes: None,
            ambiguous_width: 1,
            url_exemption: UrlExemption::default(),
            ignore: Ignore::default(),
            trailer_known_keys: Vec::new(),
            trailer_allowed_keys: None,
            trailer_required_keys: None,
            trailer_key_case: None,
            breaking_change_marker_policy: BreakingChangeMarkerPolicy::default(),
            breaking_change_token_style: BreakingChangeTokenStyle::default(),
            rules,
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    #[serde(
        default,
        rename = "$schema",
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    schema: Option<String>,
    version: u64,
    #[serde(default)]
    conventional: Conventional,
    #[serde(default, rename = "display-width")]
    display_width: DisplayWidth,
    #[serde(default)]
    ignore: Ignore,
    #[serde(default)]
    trailer: TrailerConfig,
    #[serde(default, deserialize_with = "deserialize_unique_rule_map")]
    rules: BTreeMap<String, RawRule>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
struct TrailerConfig {
    additional_known_keys: Vec<String>,
    #[serde(
        default,
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    allowed_keys: Option<Vec<String>>,
    #[serde(
        default,
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    required_keys: Option<Vec<String>>,
    #[serde(
        default,
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    key_case: Option<TrailerKeyCase>,
}

pub(crate) fn valid_trailer_key(key: &str) -> bool {
    !key.is_empty()
        && key.split('-').all(|segment| {
            !segment.is_empty() && segment.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
struct Conventional {
    #[serde(
        default,
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    types: Option<Vec<String>>,
    scope_required: bool,
    #[serde(
        default,
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    allowed_scopes: Option<Vec<String>>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
struct DisplayWidth {
    #[serde(
        default,
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    ambiguous_width: Option<usize>,
    url_exemption: UrlExemption,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RawRule {
    #[serde(
        default,
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    enabled: Option<bool>,
    #[serde(
        default,
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    severity: Option<Severity>,
    #[serde(
        default,
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    thresholds: Option<Vec<Threshold>>,
    #[serde(
        default,
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    policy: Option<BreakingChangeMarkerPolicy>,
    #[serde(
        default,
        deserialize_with = "deserialize_non_null_option",
        skip_serializing_if = "Option::is_none"
    )]
    style: Option<BreakingChangeTokenStyle>,
}

impl Config {
    /// Returns a plain JSON representation of the built-in defaults.
    pub fn default_json() -> Result<String, serde_json::Error> {
        let config = Self::default();
        let rules = RULE_METADATA
            .iter()
            // Setting-controlled rules must not be emitted as overrides, or edits to
            // their settings would not activate them.
            .filter(|metadata| !matches!(metadata.kind, RuleKind::Scope | RuleKind::TrailerPolicy))
            .map(|metadata| {
                let rule = &config.rules[metadata.id];
                let has_thresholds = metadata.kind.supports_thresholds();
                (
                    metadata.id.to_string(),
                    RawRule {
                        enabled: Some(rule.enabled),
                        severity: (!has_thresholds).then_some(rule.severity),
                        thresholds: has_thresholds.then(|| rule.thresholds.clone()),
                        policy: (metadata.id == "breaking-change-marker-style")
                            .then_some(config.breaking_change_marker_policy),
                        style: (metadata.id == "breaking-change-token-style")
                            .then_some(config.breaking_change_token_style),
                    },
                )
            })
            .collect();
        serde_json::to_string_pretty(&RawConfig {
            schema: Some(CONFIG_SCHEMA_URL.to_owned()),
            version: 1,
            conventional: Conventional {
                types: Some(config.types),
                scope_required: config.rules["scope-required"].enabled,
                allowed_scopes: config.allowed_scopes,
            },
            display_width: DisplayWidth {
                ambiguous_width: Some(config.ambiguous_width),
                url_exemption: config.url_exemption,
            },
            ignore: config.ignore,
            trailer: TrailerConfig {
                additional_known_keys: config.trailer_known_keys,
                allowed_keys: config.trailer_allowed_keys,
                required_keys: config.trailer_required_keys,
                key_case: config.trailer_key_case,
            },
            rules,
        })
    }

    pub fn parse(input: &str) -> Result<Self, String> {
        Self::parse_diagnostic(input).map_err(|diagnostic| diagnostic.message)
    }

    /// Parses the same JSONC as [`Self::parse`], preserving an optional source range.
    pub fn parse_diagnostic(input: &str) -> Result<Self, ConfigDiagnostic> {
        let raw: RawConfig = parse_to_serde_value(input, &JSONC_OPTIONS).map_err(|e| {
            let range = e.range();
            ConfigDiagnostic {
                message: e.to_string(),
                // The deserializer synthesizes a null token at EOF for an empty document.
                // A zero-width custom error therefore has no trustworthy source token.
                range: if (matches!(e.kind(), jsonc_parser::errors::ParseErrorKind::Custom(_))
                    && range.start == range.end)
                    || range.start > range.end
                    || input.get(range.start..range.end).is_none()
                {
                    None
                } else {
                    Some(range.start..range.end)
                },
            }
        })?;
        if raw.version != 1 {
            return Err(semantic_diagnostic(
                input,
                "version must be 1",
                &[SourcePart::Property("version")],
            ));
        }

        let mut config = Self {
            ignore: raw.ignore,
            url_exemption: raw.display_width.url_exemption,
            ..Self::default()
        };
        if let Some(index) = raw
            .trailer
            .additional_known_keys
            .iter()
            .position(|key| !valid_trailer_key(key))
        {
            return Err(semantic_diagnostic(
                input,
                "trailer additional-known-keys must contain only valid Trailer keys",
                &[
                    SourcePart::Property("trailer"),
                    SourcePart::Property("additional-known-keys"),
                    SourcePart::Index(index),
                ],
            ));
        }
        for (name, keys) in [
            ("allowed-keys", &raw.trailer.allowed_keys),
            ("required-keys", &raw.trailer.required_keys),
        ] {
            if let Some(index) = keys
                .as_ref()
                .and_then(|keys| keys.iter().position(|key| !valid_trailer_key(key)))
            {
                return Err(semantic_diagnostic(
                    input,
                    format!("trailer {name} must contain only valid Trailer keys"),
                    &[
                        SourcePart::Property("trailer"),
                        SourcePart::Property(name),
                        SourcePart::Index(index),
                    ],
                ));
            }
        }
        for (name, keys) in [
            (
                "additional-known-keys",
                Some(&raw.trailer.additional_known_keys),
            ),
            ("allowed-keys", raw.trailer.allowed_keys.as_ref()),
            ("required-keys", raw.trailer.required_keys.as_ref()),
        ] {
            if let Some(index) = keys.and_then(|keys| {
                keys.iter()
                    .position(|key| key.eq_ignore_ascii_case("BREAKING-CHANGE"))
            }) {
                return Err(semantic_diagnostic(
                    input,
                    format!("trailer {name} must not contain reserved key BREAKING-CHANGE"),
                    &[
                        SourcePart::Property("trailer"),
                        SourcePart::Property(name),
                        SourcePart::Index(index),
                    ],
                ));
            }
        }
        config.trailer_known_keys = raw.trailer.additional_known_keys;
        config.trailer_allowed_keys = raw.trailer.allowed_keys;
        config.trailer_required_keys = raw.trailer.required_keys;
        config.trailer_key_case = raw.trailer.key_case;
        for policy in TRAILER_POLICY_METADATA {
            let present = policy.setting.is_configured(&config);
            config.rules.get_mut(policy.rule_id).unwrap().enabled = present;
        }
        if let Some(types) = raw.conventional.types {
            config.types = types;
        }

        config.rules.get_mut("scope-required").unwrap().enabled = raw.conventional.scope_required;
        if let Some(scopes) = raw.conventional.allowed_scopes {
            config.rules.get_mut("scope-enum").unwrap().enabled = true;
            config.allowed_scopes = Some(scopes);
        }
        if let Some(width) = raw.display_width.ambiguous_width {
            if !matches!(width, 1 | 2) {
                return Err(semantic_diagnostic(
                    input,
                    "ambiguous-width must be 1 or 2",
                    &[
                        SourcePart::Property("display-width"),
                        SourcePart::Property("ambiguous-width"),
                    ],
                ));
            }
            config.ambiguous_width = width;
        }
        for (id, override_rule) in raw.rules {
            let metadata = RULE_METADATA
                .iter()
                .find(|metadata| metadata.id == id)
                .ok_or_else(|| {
                    semantic_diagnostic(
                        input,
                        format!("unknown rule: {id}"),
                        &[SourcePart::Property("rules"), SourcePart::Key(&id)],
                    )
                })?;
            if let Some(policy) = override_rule.policy {
                if id != "breaking-change-marker-style" {
                    return Err(semantic_diagnostic(
                        input,
                        format!("{id} does not support policy"),
                        &[
                            SourcePart::Property("rules"),
                            SourcePart::Property(&id),
                            SourcePart::Property("policy"),
                        ],
                    ));
                }
                config.breaking_change_marker_policy = policy;
            }
            if let Some(style) = override_rule.style {
                if id != "breaking-change-token-style" {
                    return Err(semantic_diagnostic(
                        input,
                        format!("{id} does not support style"),
                        &[
                            SourcePart::Property("rules"),
                            SourcePart::Property(&id),
                            SourcePart::Property("style"),
                        ],
                    ));
                }
                config.breaking_change_token_style = style;
            }
            let rule = config.rules.get_mut(&id).unwrap();
            if let Some(enabled) = override_rule.enabled {
                rule.enabled = enabled;
            }
            if let Some(severity) = override_rule.severity {
                if !metadata.kind.supports_severity() {
                    return Err(semantic_diagnostic(
                        input,
                        format!("{id} uses thresholds, not severity"),
                        &[
                            SourcePart::Property("rules"),
                            SourcePart::Property(&id),
                            SourcePart::Property("severity"),
                        ],
                    ));
                }
                rule.severity = severity;
                for threshold in &mut rule.thresholds {
                    threshold.severity = severity;
                }
            }
            if let Some(thresholds) = override_rule.thresholds {
                if !metadata.kind.supports_thresholds() {
                    return Err(semantic_diagnostic(
                        input,
                        format!("{id} does not support thresholds"),
                        &[
                            SourcePart::Property("rules"),
                            SourcePart::Property(&id),
                            SourcePart::Property("thresholds"),
                        ],
                    ));
                }
                if override_rule.severity.is_some() {
                    return Err(semantic_diagnostic(
                        input,
                        format!("{id} cannot specify both severity and thresholds"),
                        &[SourcePart::Property("rules"), SourcePart::Property(&id)],
                    ));
                }
                let invalid_index = thresholds
                    .windows(2)
                    .position(|pair| {
                        pair[0].limit >= pair[1].limit || pair[0].severity > pair[1].severity
                    })
                    .map(|index| index + 1);
                if thresholds.is_empty() || invalid_index.is_some() {
                    let mut path = vec![
                        SourcePart::Property("rules"),
                        SourcePart::Property(&id),
                        SourcePart::Property("thresholds"),
                    ];
                    if let Some(index) = invalid_index {
                        path.push(SourcePart::Index(index));
                    }
                    return Err(semantic_diagnostic(
                        input,
                        format!("{id} has invalid thresholds"),
                        &path,
                    ));
                }
                rule.thresholds = thresholds;
            }
        }
        if config.rules["type-enum"].enabled && config.types.is_empty() {
            return Err(semantic_diagnostic(
                input,
                "types must not be empty when type-enum is enabled",
                &[
                    SourcePart::Property("conventional"),
                    SourcePart::Property("types"),
                ],
            ));
        }
        if raw.conventional.scope_required
            && config.allowed_scopes.as_ref().is_some_and(Vec::is_empty)
        {
            return Err(semantic_diagnostic(
                input,
                "scope-required cannot be combined with empty allowed-scopes",
                &[SourcePart::Property("conventional")],
            ));
        }
        if config.rules["scope-enum"].enabled && config.allowed_scopes.is_none() {
            return Err(semantic_diagnostic(
                input,
                "scope-enum requires allowed-scopes",
                &[
                    SourcePart::Property("rules"),
                    SourcePart::Property("scope-enum"),
                    SourcePart::Property("enabled"),
                ],
            ));
        }
        for policy in TRAILER_POLICY_METADATA {
            if config.rules[policy.rule_id].enabled && !policy.setting.is_configured(&config) {
                return Err(semantic_diagnostic(
                    input,
                    format!(
                        "{} requires trailer {}",
                        policy.rule_id,
                        policy.setting.name()
                    ),
                    &[
                        SourcePart::Property("rules"),
                        SourcePart::Property(policy.rule_id),
                        SourcePart::Property("enabled"),
                    ],
                ));
            }
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_rule_preserves_its_defaults_and_supported_settings() {
        let cases = [
            ("header-format", true, true, false),
            ("type-enum", true, true, false),
            ("type-case", true, true, false),
            ("scope-required", false, true, false),
            ("scope-enum", false, true, false),
            ("subject-empty", true, true, false),
            ("header-trim", true, true, false),
            ("subject-full-stop", true, true, false),
            ("header-max-width", true, false, true),
            ("section-separator", true, true, false),
            ("body-max-width", true, true, true),
            ("trailer-max-width", true, true, true),
            ("trailer-format", true, true, false),
            ("trailer-empty-value", true, true, false),
            ("breaking-change-marker-style", true, true, false),
            ("breaking-change-token-style", true, true, false),
            ("breaking-change-empty-explanation", true, true, false),
            ("trailer-key-enum", false, true, false),
            ("trailer-key-required", false, true, false),
            ("trailer-key-case", false, true, false),
            ("line-trailing-whitespace", true, true, false),
            ("control-character", true, true, false),
        ];
        assert_eq!(RULES, cases.map(|(id, _, _, _)| id));
        let defaults = Config::default();
        assert_eq!(defaults.rules.len(), cases.len());
        for (id, default_enabled, supports_severity, supports_thresholds) in cases {
            let default = &defaults.rules[id];
            assert_eq!(default.enabled, default_enabled, "{id}");
            assert_eq!(
                default.severity,
                if matches!(
                    id,
                    "trailer-key-enum"
                        | "trailer-key-case"
                        | "breaking-change-marker-style"
                        | "breaking-change-token-style"
                        | "trailer-max-width"
                ) {
                    Severity::Warning
                } else {
                    Severity::Error
                },
                "{id}"
            );
            let expected_thresholds = match id {
                "header-max-width" => vec![
                    Threshold {
                        limit: 50,
                        severity: Severity::Warning,
                    },
                    Threshold {
                        limit: 72,
                        severity: Severity::Error,
                    },
                ],
                "body-max-width" => vec![Threshold {
                    limit: 72,
                    severity: Severity::Error,
                }],
                "trailer-max-width" => vec![Threshold {
                    limit: 100,
                    severity: Severity::Warning,
                }],
                _ => vec![],
            };
            assert_eq!(default.thresholds, expected_thresholds, "{id}");

            let parse = |settings: &str| {
                Config::parse(&format!(r#"{{"version":1,"rules":{{"{id}":{settings}}}}}"#))
            };
            let severity = parse(r#"{"enabled":false,"severity":"warning"}"#);
            if supports_severity {
                let rule = &severity.unwrap().rules[id];
                assert!(!rule.enabled, "{id}");
                assert_eq!(rule.severity, Severity::Warning, "{id}");
                assert!(
                    rule.thresholds
                        .iter()
                        .all(|t| t.severity == Severity::Warning),
                    "{id}"
                );
            } else {
                assert_eq!(
                    severity.unwrap_err(),
                    format!("{id} uses thresholds, not severity")
                );
            }

            let thresholds =
                parse(r#"{"enabled":false,"thresholds":[{"limit":10,"severity":"warning"}]}"#);
            if supports_thresholds {
                let rule = &thresholds.unwrap().rules[id];
                assert!(!rule.enabled, "{id}");
                assert_eq!(
                    rule.thresholds,
                    [Threshold {
                        limit: 10,
                        severity: Severity::Warning
                    }],
                    "{id}"
                );
                assert_eq!(
                    parse(r#"{"thresholds":[]}"#).unwrap_err(),
                    format!("{id} has invalid thresholds")
                );
            } else {
                assert_eq!(
                    thresholds.unwrap_err(),
                    format!("{id} does not support thresholds")
                );
            }

            let both =
                parse(r#"{"severity":"warning","thresholds":[{"limit":10,"severity":"warning"}]}"#);
            let expected_error = if !supports_severity {
                format!("{id} uses thresholds, not severity")
            } else if !supports_thresholds {
                format!("{id} does not support thresholds")
            } else {
                format!("{id} cannot specify both severity and thresholds")
            };
            assert_eq!(both.unwrap_err(), expected_error);
        }
        assert_eq!(
            Config::parse(r#"{"version":1,"rules":{"unknown":{}}}"#).unwrap_err(),
            "unknown rule: unknown"
        );
    }

    #[test]
    fn repository_configuration_preserves_its_allowed_types() {
        let config = Config::parse(include_str!("../commit-msg-lint.jsonc")).unwrap();
        assert_eq!(
            config.types,
            ["chore", "docs", "feat", "fix", "refactor", "test"]
        );
    }

    #[test]
    fn generated_default_json_round_trips_all_default_settings() {
        let json = Config::default_json().unwrap();
        assert_eq!(Config::parse(&json).unwrap(), Config::default());
        assert!(json.starts_with("{\n"));
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["$schema"], CONFIG_SCHEMA_URL);
        assert!(!json.contains("/*"));
        assert!(!json.contains(",\n  }"));
        assert!(!json.contains(",\n}"));
    }

    #[test]
    fn generated_defaults_leave_scope_rules_controlled_by_conventional_settings() {
        let json = Config::default_json().unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(value["rules"].get("scope-required").is_none());
        assert!(value["rules"].get("scope-enum").is_none());
        let json = json.replace(
            "\"scope-required\": false",
            "\"scope-required\": true,\n    \"allowed-scopes\": [\"cli\"]",
        );
        let config = Config::parse(&json).unwrap();
        assert!(config.rules["scope-required"].enabled);
        assert!(config.rules["scope-enum"].enabled);
        assert_eq!(config.allowed_scopes, Some(vec!["cli".to_owned()]));
    }

    #[test]
    fn configuration_partially_overrides_profile() {
        let config = Config::parse(
            r#"
{
  "version": 1,
  "conventional": {
    "types": ["feat"],
    "scope-required": true,
    "allowed-scopes": ["cli"],
  },
  "rules": {
    "scope-required": { "enabled": false },
    "subject-full-stop": { "severity": "warning" },
    "header-max-width": {
      "thresholds": [
        { "limit": 10, "severity": "warning" },
        { "limit": 20, "severity": "error" },
      ],
    },
  },
}
// JSONC allows comments and trailing commas, but no other JSON5 syntax.
"#,
        )
        .unwrap();
        assert_eq!(config.types, ["feat"]);
        assert!(!config.rules["scope-required"].enabled);
        assert!(config.rules["scope-enum"].enabled);
        assert_eq!(
            config.rules["subject-full-stop"].severity,
            Severity::Warning
        );
        assert_eq!(config.rules["header-max-width"].thresholds[1].limit, 20);
        assert!(config.rules["type-case"].enabled);
    }

    #[test]
    fn accepts_both_comment_forms_and_comment_markers_inside_strings() {
        let config = Config::parse(
            r#"{
              // line comment
              "version": 1,
              "conventional": { "types": ["feat//api", "fix/*api*/"] },
              "rules": { "type-case": { "enabled": false } /* block comment */ },
            }"#,
        )
        .unwrap();
        assert_eq!(config.types, ["feat//api", "fix/*api*/"]);
        assert!(!config.rules["type-case"].enabled);
    }

    #[test]
    fn omitted_optional_settings_preserve_their_defaults() {
        let config = Config::parse(r#"{ "version": 1 }"#).unwrap();
        let defaults = Config::default();
        assert_eq!(config.types, defaults.types);
        assert_eq!(config.allowed_scopes, defaults.allowed_scopes);
        assert_eq!(config.ambiguous_width, defaults.ambiguous_width);
        assert_eq!(config.url_exemption, UrlExemption::Uri);
        assert_eq!(config.rules["type-case"], defaults.rules["type-case"]);
        assert_eq!(
            config.rules["header-max-width"],
            defaults.rules["header-max-width"]
        );
    }

    #[test]
    fn rejects_null_in_every_optional_configuration_field() {
        for input in [
            r#"{"version":1,"$schema":null}"#,
            r#"{"version":1,"conventional":{"types":null}}"#,
            r#"{"version":1,"conventional":{"allowed-scopes":null}}"#,
            r#"{"version":1,"display-width":{"ambiguous-width":null}}"#,
            r#"{"version":1,"display-width":{"url-exemption":null}}"#,
            r#"{"version":1,"rules":{"type-case":{"enabled":null}}}"#,
            r#"{"version":1,"rules":{"type-case":{"severity":null}}}"#,
            r#"{"version":1,"rules":{"header-max-width":{"thresholds":null}}}"#,
            r#"{"version":1,"conventional":null}"#,
            r#"{"version":1,"display-width":null}"#,
            r#"{"version":1,"rules":null}"#,
        ] {
            assert!(Config::parse(input).is_err(), "accepted {input}");
        }
    }

    #[test]
    fn rejects_duplicate_keys_in_structs_and_dynamic_rule_maps() {
        for input in [
            r#"{"version":1,"version":1}"#,
            r#"{"version":1,"ver\u0073ion":1}"#,
            r#"{"version":1,"rules":{"type-case":{"enabled":true,"enabled":false}}}"#,
            r#"{"version":1,"rules":{"type-case":{},"type-case":{}}}"#,
            r#"{"version":1,"rules":{"type-case":{},"type-\u0063ase":{}}}"#,
        ] {
            assert!(Config::parse(input).is_err(), "accepted duplicate {input}");
        }
    }

    #[test]
    fn rejects_invalid_jsonc_json5_extensions_unknown_keys_and_rule_relationships() {
        for input in [
            "",
            r#"{"version":2}"#,
            r#"{"version":1,"unexpected":true}"#,
            r#"{"version":1,"rules":{"unknown":{"enabled":true}}}"#,
            r#"{"version":1,"rules":{"type-case":{"thresholds":[]}}}"#,
            r#"{"version":1,"rules":{"type-case":{"severity":"fatal"}}}"#,
            r#"{"version":1,"display-width":{"ambiguous-width":3}}"#,
            r#"{"version":1,"display-width":{"url-exemption":"URI"}}"#,
            r#"{"version":1,"display-width":{"url-exemption":"other"}}"#,
            r#"{"version":1,"conventional":{"types":[]}}"#,
            r#"{"version":1,"conventional":{"scope-required":true,"allowed-scopes":[]}}"#,
            r#"{"version":1,"rules":{"scope-enum":{"enabled":true}}}"#,
            r#"{"version":1,"rules":{"header-max-width":{"thresholds":[]}}}"#,
            r#"{"version":1,"rules":{"header-max-width":{"thresholds":[{"limit":10,"severity":"error"},{"limit":10,"severity":"error"}]}}}"#,
            r#"{"version":1,"rules":{"header-max-width":{"thresholds":[{"limit":10,"severity":"error"},{"limit":20,"severity":"warning"}]}}}"#,
            r#"{version:1}"#,
            r#"{'version':1}"#,
            r#"{"version":1,,}"#,
            r#"{"version":1 "conventional":{}}"#,
            r#"{"version":0x1}"#,
            r#"{"version":+1}"#,
            r#"{"version":.1}"#,
            r#"{"version":1.}"#,
            r#"{"version":Infinity}"#,
            r#"{"version":1,"conventional":{"types":['fix']}}"#,
        ] {
            assert!(Config::parse(input).is_err(), "accepted {input:?}");
        }
        assert!(Config::parse(
            r#"{"version":1,"conventional":{"types":[]},"rules":{"type-enum":{"enabled":false}}}"#
        )
        .is_ok());
    }
}
