use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use fluent_uri::{Iri, Uri};

use crate::config::{
    BreakingChangeMarkerPolicy, BreakingChangeTokenStyle, Config, Severity, TrailerKeyCase,
    UrlExemption, valid_trailer_key,
};
use crate::input::{Line, filtered_lines, input_lines};

mod trailer;
use trailer::TrailerLine;

#[derive(Debug)]
pub struct Diagnostic {
    pub line: usize,
    /// Half-open UTF-8 byte range in the original input; empty for an insertion point.
    pub range: Range<usize>,
    pub rule: &'static str,
    pub severity: Severity,
    pub message: String,
}

struct Header<'a> {
    kind: &'a str,
    scope: Option<&'a str>,
    subject: &'a str,
}

fn parse_header(line: &str) -> Option<Header<'_>> {
    let bytes = line.as_bytes();
    if !bytes.first()?.is_ascii_alphabetic() {
        return None;
    }
    let mut pos = 1;
    while pos < bytes.len() && (bytes[pos].is_ascii_alphanumeric() || bytes[pos] == b'-') {
        pos += 1;
    }
    let kind = &line[..pos];
    let mut scope = None;
    if bytes.get(pos) == Some(&b'(') {
        let start = pos + 1;
        let end = line[start..].find(')')? + start;
        let value = &line[start..end];
        if value.is_empty() || value.chars().any(|c| c.is_whitespace() || c == '(') {
            return None;
        }
        scope = Some(value);
        pos = end + 1;
    }
    if bytes.get(pos) == Some(&b'!') {
        pos += 1;
    }
    if !line[pos..].starts_with(": ") {
        return None;
    }
    let subject = &line[pos + 2..];
    if subject.starts_with(' ') {
        return None;
    }
    Some(Header {
        kind,
        scope,
        subject,
    })
}

// Git's `isspace` (sane-ctype) accepts only SP, HT, LF and CR; VT, FF and
// non-ASCII whitespace are ordinary characters.
fn is_git_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

#[doc(hidden)]
pub fn is_blank_line(text: &str) -> bool {
    text.chars().all(is_git_space)
}

#[doc(hidden)]
pub fn starts_with_git_space(text: &str) -> bool {
    text.chars().next().is_some_and(is_git_space)
}

fn is_url_exemption_prefix(prefix: &str) -> bool {
    let token = match (prefix.starts_with('['), prefix.ends_with(']')) {
        (true, true) if prefix.len() > 2 => &prefix[1..prefix.len() - 1],
        (false, false) => prefix,
        _ => return false,
    };
    valid_trailer_key(token)
}

fn is_http_scheme(scheme: &str) -> bool {
    scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
}

fn is_url_exempt_line(text: &str, mode: UrlExemption) -> bool {
    if mode == UrlExemption::None {
        return false;
    }
    let text = text.trim_matches(|character| matches!(character, ' ' | '\t'));
    let identifier = match text.split_once(':') {
        Some((prefix, value)) if is_url_exemption_prefix(prefix) && value.starts_with(' ') => {
            value.trim_start_matches(' ')
        }
        _ => text,
    };
    let identifier = identifier
        .strip_prefix('<')
        .and_then(|identifier| identifier.strip_suffix('>'))
        .unwrap_or(identifier);

    match mode {
        UrlExemption::Uri => Uri::parse(identifier).is_ok_and(|uri| {
            is_http_scheme(uri.scheme().as_str())
                && uri
                    .authority()
                    .is_some_and(|authority| !authority.host().is_empty())
        }),
        UrlExemption::Iri => Iri::parse(identifier).is_ok_and(|iri| {
            is_http_scheme(iri.scheme().as_str())
                && iri
                    .authority()
                    .is_some_and(|authority| !authority.host().is_empty())
        }),
        UrlExemption::None => false,
    }
}

fn valid_trailer_key_case(key: &str, pattern: TrailerKeyCase) -> bool {
    let mut first = true;
    for byte in key.bytes() {
        if byte == b'-' && pattern == TrailerKeyCase::PascalKebabCase {
            first = true;
        } else if byte.is_ascii_alphabetic() {
            let uppercase = first && pattern != TrailerKeyCase::KebabCase;
            if byte.is_ascii_uppercase() != uppercase {
                return false;
            }
            first = false;
        }
    }
    true
}

fn forbidden_control(c: char) -> bool {
    (c <= '\u{1f}' || ('\u{7f}'..='\u{9f}').contains(&c))
        || ('\u{202a}'..='\u{202e}').contains(&c)
        || ('\u{2066}'..='\u{2069}').contains(&c)
}

// unicode-width 0.2.2 evaluates strings right-to-left. ASCII letters and the
// selected kana and CJK ideographs always produce DEFAULT state in both modes,
// regardless of the following state. They are neither presentation-sequence
// bases nor ligature/solidus-transparent. Thus a grapheme starting with one
// separates prefix measurements, even if it contains subsequent marks. These
// ranges must be rechecked if unicode-width changes. Other grapheme boundaries
// need not separate measurements: ligatures can cross them through arbitrarily
// many combining characters.
fn width_overflow_start(text: &str, limit: usize, cjk: bool) -> Option<usize> {
    // Lines contain no LF, so ASCII characters are each one column and one
    // grapheme, including a standalone CR.
    if text.is_ascii() {
        return (limit < text.len()).then_some(limit);
    }

    // Bound repeated measurements even when no safe reset occurs. A single
    // oversized grapheme also takes this path instead of being remeasured.
    const MAX_SEGMENT_BYTES: usize = 256;
    let mut segment_start = 0;
    let mut base = 0;
    let mut previous = 0;
    let mut boundary = None;
    for (start, cluster) in text.grapheme_indices(true) {
        let first = cluster.chars().next().unwrap();
        if first.is_ascii_alphabetic()
            || matches!(first, '\u{3041}'..='\u{3096}' | '\u{30a1}'..='\u{30fa}' | '\u{4e00}'..='\u{9fff}')
        {
            segment_start = start;
            base = previous;
        }
        let end = start + cluster.len();
        if end - segment_start > MAX_SEGMENT_BYTES {
            return None;
        }
        let segment = &text[segment_start..end];
        let current = base
            + if cjk {
                segment.width_cjk()
            } else {
                segment.width()
            };
        if current < previous {
            return None;
        }
        if current > limit && boundary.is_none() {
            boundary = Some(start);
        }
        previous = current;
    }
    boundary
}

struct Linter<'a> {
    config: &'a Config,
    diagnostics: Vec<Diagnostic>,
    lines: &'a [Line<'a>],
}

impl Linter<'_> {
    fn report(&mut self, line: usize, rule: &'static str, message: impl Into<String>) {
        let range = self
            .lines
            .binary_search_by_key(&line, |item| item.number)
            .ok()
            .map_or(0..0, |index| {
                let item = self.lines[index];
                item.offset..item.offset + item.text().len()
            });
        self.report_range(line, rule, message, range);
    }

    fn report_range(
        &mut self,
        line: usize,
        rule: &'static str,
        message: impl Into<String>,
        range: Range<usize>,
    ) {
        let settings = &self.config.rules[rule];
        if settings.enabled {
            self.diagnostics.push(Diagnostic {
                line,
                range,
                rule,
                severity: settings.severity,
                message: message.into(),
            });
        }
    }

    fn width(&mut self, line: usize, rule: &'static str, text: &str) {
        let settings = &self.config.rules[rule];
        if !settings.enabled {
            return;
        }
        let width = if self.config.ambiguous_width == 2 {
            text.width_cjk()
        } else {
            text.width()
        };
        if let Some(threshold) = settings.thresholds.iter().rev().find(|t| width > t.limit) {
            let start =
                width_overflow_start(text, threshold.limit, self.config.ambiguous_width == 2)
                    .unwrap_or(0);
            self.diagnostics.push(Diagnostic {
                line,
                range: self
                    .lines
                    .binary_search_by_key(&line, |item| item.number)
                    .ok()
                    .map_or(0..0, |index| {
                        let offset = self.lines[index].offset;
                        offset + start..offset + text.len()
                    }),
                rule,
                severity: threshold.severity,
                message: format!("display width {width} exceeds {}", threshold.limit),
            });
        }
    }
}

fn check_marker_style(
    linter: &mut Linter<'_>,
    parsed: Option<&Header<'_>>,
    header: &str,
    line: usize,
    offset: usize,
    footer: bool,
) {
    let Some(parsed) = parsed else { return };
    let colon = header.len() - parsed.subject.len() - 2;
    let bang = colon > 0 && header.as_bytes()[colon - 1] == b'!';
    let policy = linter.config.breaking_change_marker_policy;
    let missing_bang = footer
        && !bang
        && matches!(
            policy,
            BreakingChangeMarkerPolicy::RequireBang | BreakingChangeMarkerPolicy::RequireBoth
        );
    let forbidden_bang = bang && policy == BreakingChangeMarkerPolicy::FooterOnly;
    let missing_footer = bang
        && !footer
        && matches!(
            policy,
            BreakingChangeMarkerPolicy::RequireFooter | BreakingChangeMarkerPolicy::RequireBoth
        );
    if missing_bang {
        linter.report_range(
            line,
            "breaking-change-marker-style",
            "breaking change requires ! in the header",
            offset + colon..offset + colon,
        );
    } else if forbidden_bang {
        linter.report_range(
            line,
            "breaking-change-marker-style",
            "! is forbidden in the header",
            offset + colon - 1..offset + colon,
        );
    } else if missing_footer {
        linter.report_range(
            line,
            "breaking-change-marker-style",
            "breaking change requires a footer",
            offset..offset,
        );
    }
}

/// Lints the original input without removing comments or scissors lines.
/// Diagnostic ranges are half-open UTF-8 byte offsets into `input`.
pub fn lint(input: &str, config: &Config) -> Vec<Diagnostic> {
    lint_lines(&input_lines(input), config)
}

/// Lints input after optionally removing comment lines and cutting at scissors.
///
/// Matching uses the supplied literal prefix and the original line endings.
/// Diagnostics retain their one-based line numbers and half-open UTF-8 byte
/// ranges in the original input. If every line is filtered, the Header format
/// diagnostic (when enabled) has range `0..0`.
pub fn lint_filtered(
    input: &str,
    config: &Config,
    comment_prefix: &str,
    strip_comments: bool,
    cut_scissors: bool,
) -> Vec<Diagnostic> {
    lint_lines(
        &filtered_lines(input, comment_prefix, strip_comments, cut_scissors),
        config,
    )
}

fn lint_lines(lines: &[Line<'_>], config: &Config) -> Vec<Diagnostic> {
    let mut linter = Linter {
        config,
        diagnostics: Vec::new(),
        lines,
    };
    let all_filtered = lines.is_empty();
    let header = lines.first().copied().unwrap_or(Line {
        number: 1,
        offset: 0,
        raw: "",
        has_lf: false,
    });
    let header_offset = header.offset;
    let header_line = header.number;
    let header = header.text();

    let autosquash = ["fixup! ", "amend! ", "squash! "]
        .iter()
        .any(|prefix| header.starts_with(prefix));
    let merge = [
        "Merge branch ",
        "Merge tag ",
        "Merge remote-tracking branch ",
        "Merge pull request ",
        "Automatic merge",
    ]
    .iter()
    .any(|prefix| header.starts_with(prefix))
        || header
            .strip_prefix("Merge ")
            .is_some_and(|rest| rest.contains(" into "))
        || header
            .strip_prefix("Merged ")
            .is_some_and(|rest| rest.contains(" in ") || rest.contains(" into "))
        || header
            .strip_prefix("Merged PR ")
            .is_some_and(|rest| rest.contains(": "))
        || header
            .strip_prefix("Auto-merged ")
            .is_some_and(|rest| rest.contains(" into "));
    let revert = ["Revert ", "Reapply ", "revert ", "reapply "]
        .iter()
        .any(|prefix| header.starts_with(prefix));
    if (config.ignore.autosquash && autosquash)
        || (config.ignore.merge && merge)
        || (config.ignore.revert && revert)
        || config
            .ignore
            .header_patterns
            .iter()
            .any(|pattern| pattern.is_match(header))
    {
        return Vec::new();
    }

    let leading = header.len() - header.trim_start().len();
    let trailing = header.trim_end().len();
    if leading > 0 {
        linter.report_range(
            header_line,
            "header-trim",
            "header has leading or trailing whitespace",
            header_offset..header_offset + leading,
        );
    }
    if trailing < header.len() && trailing >= leading {
        linter.report_range(
            header_line,
            "header-trim",
            "header has leading or trailing whitespace",
            header_offset + trailing..header_offset + header.len(),
        );
    }
    linter.width(header_line, "header-max-width", header);
    let parsed_header = parse_header(header);
    if let Some(parsed) = &parsed_header {
        if !config
            .types
            .iter()
            .any(|kind| kind.eq_ignore_ascii_case(parsed.kind))
        {
            linter.report_range(
                header_line,
                "type-enum",
                "type is not in the allowed list",
                header_offset..header_offset + parsed.kind.len(),
            );
        }
        if parsed.kind.bytes().any(|b| b.is_ascii_uppercase()) {
            linter.report_range(
                header_line,
                "type-case",
                "type must be lowercase",
                header_offset..header_offset + parsed.kind.len(),
            );
        }
        if parsed.scope.is_none() {
            let pos = header_offset + parsed.kind.len();
            linter.report_range(header_line, "scope-required", "scope is required", pos..pos);
        }
        if let Some(scope) = parsed.scope
            && let Some(allowed) = &config.allowed_scopes
            && !allowed.iter().any(|value| value == scope)
        {
            let start = header_offset + parsed.kind.len() + 1;
            linter.report_range(
                header_line,
                "scope-enum",
                "scope is not in the allowed list",
                start..start + scope.len(),
            );
        }
        if parsed.subject.is_empty() {
            let pos = header_offset + header.len();
            linter.report_range(
                header_line,
                "subject-empty",
                "subject must not be empty",
                pos..pos,
            );
        }
        if parsed.subject.ends_with('.') {
            let end = header_offset + header.len();
            linter.report_range(
                header_line,
                "subject-full-stop",
                "subject must not end with a full stop",
                end - 1..end,
            );
        }
    } else {
        linter.report(
            header_line,
            "header-format",
            if all_filtered {
                "header does not match the Conventional Commit format (all lines were removed by filtering)"
            } else {
                "header does not match the Conventional Commit format"
            },
        );
    }

    for (index, line) in lines.iter().enumerate() {
        let text = line.text();
        for (pos, c) in text.char_indices().filter(|(_, c)| forbidden_control(*c)) {
            linter.report_range(
                line.number,
                "control-character",
                "line contains a forbidden control character",
                line.offset + pos..line.offset + pos + c.len_utf8(),
            );
        }
        if index > 0 && text.trim_end() != text {
            linter.report_range(
                line.number,
                "line-trailing-whitespace",
                "line has trailing whitespace",
                line.offset + text.trim_end().len()..line.offset + text.len(),
            );
        }
    }

    let blank = |i: usize| is_blank_line(lines[i].text());
    let known_keys: Vec<&str> = config
        .trailer_known_keys
        .iter()
        .chain(config.trailer_allowed_keys.iter().flatten())
        .chain(config.trailer_required_keys.iter().flatten())
        .map(String::as_str)
        .collect();
    let mut present_keys = Vec::new();
    if let Some(recognition) = trailer::recognize(lines, &known_keys) {
        let first = recognition.first_content;
        let trailer_lines = &recognition.trailer_lines;
        let breaking_footers = &recognition.breaking_footers;
        for breaking_footer in breaking_footers {
            let line = lines[breaking_footer.index];
            let range = line.offset..line.offset + breaking_footer.key.len();
            if !breaking_footer.valid_separator() {
                linter.report(
                    line.number,
                    "trailer-format",
                    "invalid breaking change separator",
                );
            }
            let wrong_style = match config.breaking_change_token_style {
                BreakingChangeTokenStyle::Any => false,
                BreakingChangeTokenStyle::SpaceOnly => breaking_footer.key == "BREAKING-CHANGE",
                BreakingChangeTokenStyle::HyphenOnly => breaking_footer.key == "BREAKING CHANGE",
            };
            if wrong_style {
                linter.report_range(
                    line.number,
                    "breaking-change-token-style",
                    "breaking-change footer token does not match the configured style",
                    range.clone(),
                );
            }
            if breaking_footer.value.chars().all(char::is_whitespace)
                && (breaking_footer.index + 1..breaking_footer.end)
                    .all(|i| lines[i].text().chars().all(char::is_whitespace))
            {
                linter.report_range(
                    line.number,
                    "breaking-change-empty-explanation",
                    "breaking-change footer has no explanation",
                    range,
                );
            }
        }
        let first_is_footer = trailer_lines[first].is_some()
            || (first..lines.len())
                .take_while(|&i| recognition.footer_sequence_lines[i] || trailer_lines[i].is_some())
                .any(|i| recognition.breaking_lines[i] || trailer_lines[i].is_some());
        if first == 1 || (first > 2 && !first_is_footer) {
            let line = if first > 2 { lines[2] } else { lines[first] };
            linter.report_range(
                line.number,
                "section-separator",
                "header and body must be separated by one blank line",
                line.offset..line.offset,
            );
        }
        if let Some(start) = recognition.first_trailer_line {
            for i in start..lines.len() {
                if matches!(
                    trailer_lines[i],
                    Some(TrailerLine::Start(_) | TrailerLine::CherryPick)
                ) && i > first
                    && !blank(i - 1)
                    && trailer_lines[i - 1].is_none()
                    && !recognition.footer_sequence_lines[i - 1]
                {
                    linter.report_range(
                        lines[i].number,
                        "section-separator",
                        "body and footer must be separated by at least one blank line",
                        lines[i].offset..lines[i].offset,
                    );
                }
            }
        }
        for (index, line) in lines.iter().enumerate().skip(first) {
            let text = line.text();
            if let Some(trailer) = &trailer_lines[index] {
                if !matches!(
                    trailer,
                    TrailerLine::CherryPick | TrailerLine::CherryPickContinuation
                ) {
                    if !is_url_exempt_line(text, config.url_exemption) {
                        linter.width(line.number, "trailer-max-width", text);
                    }
                }
                if let TrailerLine::Start(trailer) = trailer {
                    present_keys.push(trailer.key);
                    if let Some(allowed) = &config.trailer_allowed_keys
                        && !allowed
                            .iter()
                            .chain(config.trailer_required_keys.iter().flatten())
                            .any(|key| key.eq_ignore_ascii_case(trailer.key))
                    {
                        linter.report_range(
                            line.number,
                            "trailer-key-enum",
                            "trailer key is not in the allowed list",
                            line.offset..line.offset + trailer.key.len(),
                        );
                    }
                    if let Some(pattern) = config.trailer_key_case
                        && !valid_trailer_key_case(trailer.key, pattern)
                    {
                        linter.report_range(
                            line.number,
                            "trailer-key-case",
                            format!("trailer key does not match {pattern}"),
                            line.offset..line.offset + trailer.key.len(),
                        );
                    }
                    if !trailer.valid_separator() {
                        linter.report(line.number, "trailer-format", "invalid trailer separator");
                    }
                    if trailer.has_empty_value() {
                        linter.report(line.number, "trailer-empty-value", "trailer has no value");
                    }
                }
            } else if !is_url_exempt_line(text, config.url_exemption) {
                linter.width(line.number, "body-max-width", text);
            }
        }
        if first > 1 {
            check_marker_style(
                &mut linter,
                parsed_header.as_ref(),
                header,
                header_line,
                header_offset,
                !breaking_footers.is_empty(),
            );
        }
    } else {
        check_marker_style(
            &mut linter,
            parsed_header.as_ref(),
            header,
            header_line,
            header_offset,
            false,
        );
    }
    if let Some(required) = &config.trailer_required_keys {
        let mut checked: Vec<&str> = Vec::new();
        for key in required {
            if checked.iter().any(|seen| seen.eq_ignore_ascii_case(key)) {
                continue;
            }
            checked.push(key);
            if !present_keys
                .iter()
                .any(|present| present.eq_ignore_ascii_case(key))
            {
                linter.report_range(
                    header_line,
                    "trailer-key-required",
                    format!("required trailer key {key} is missing"),
                    header_offset..header_offset,
                );
            }
        }
    }
    linter
        .diagnostics
        .sort_by(|a, b| a.line.cmp(&b.line).then(a.rule.cmp(b.rule)));
    linter.diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(input: &str) -> Vec<(usize, &'static str, Severity)> {
        lint(input, &Config::default())
            .into_iter()
            .map(|d| (d.line, d.rule, d.severity))
            .collect()
    }

    fn filtered_rules(input: &str) -> Vec<(usize, &'static str, Severity)> {
        lint_filtered(input, &Config::default(), "#", true, true)
            .into_iter()
            .map(|d| (d.line, d.rule, d.severity))
            .collect()
    }

    fn remaining(input: &str, prefix: &str, strip: bool, cut: bool) -> Vec<(usize, String)> {
        filtered_lines(input, prefix, strip, cut)
            .into_iter()
            .map(|line| (line.number, line.text().to_owned()))
            .collect()
    }

    #[test]
    fn filtering_modes_are_independent_and_cut_at_the_first_scissors() {
        let marker = "# ------------------------ >8 ------------------------";
        let input =
            format!("# intro\nfeat: change\n# note\n\nbody\n{marker}\ndiff\n{marker}\nend\n");
        let expected = [
            (false, false, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]),
            (true, false, vec![2, 4, 5, 7, 9]),
            (false, true, vec![1, 2, 3, 4, 5]),
            (true, true, vec![2, 4, 5]),
        ];
        for (strip, cut, numbers) in expected {
            let actual: Vec<_> = remaining(&input, "#", strip, cut)
                .into_iter()
                .map(|(number, _)| number)
                .collect();
            assert_eq!(actual, numbers, "strip={strip}, cut={cut}");
        }
    }

    #[test]
    fn lint_applies_each_filter_independently_before_classifying_sections() {
        let input = format!(
            "# intro\nfeat: change\n\nbody\n# ------------------------ >8 ------------------------\n{}\n",
            "x".repeat(73)
        );
        let cases = [
            (
                false,
                false,
                vec![
                    (1, "header-format", Severity::Error),
                    (2, "section-separator", Severity::Error),
                    (6, "body-max-width", Severity::Error),
                ],
            ),
            (true, false, vec![(6, "body-max-width", Severity::Error)]),
            (
                false,
                true,
                vec![
                    (1, "header-format", Severity::Error),
                    (2, "section-separator", Severity::Error),
                ],
            ),
            (true, true, vec![]),
        ];
        for (strip, cut, expected) in cases {
            let actual: Vec<_> = lint_filtered(&input, &Config::default(), "#", strip, cut)
                .into_iter()
                .map(|d| (d.line, d.rule, d.severity))
                .collect();
            assert_eq!(actual, expected, "strip={strip}, cut={cut}");
        }
    }

    #[test]
    fn comments_match_the_literal_prefix_only_at_the_start_of_raw_lines() {
        let input = "##note\n## note\n#note\n ##note\n\n\r\n##";
        assert_eq!(
            remaining(input, "##", true, false),
            vec![
                (3, "#note".into()),
                (4, " ##note".into()),
                (5, "".into()),
                (6, "".into()),
            ]
        );
        assert_eq!(
            remaining("#note\n #note", "#", true, false),
            vec![(2, " #note".into())]
        );
        assert_eq!(
            remaining("\r\nkeep", "\r", true, false),
            vec![(2, "keep".into())]
        );
    }

    #[test]
    fn scissors_requires_exact_raw_line_with_lf_and_the_literal_prefix() {
        let marker = "## ------------------------ >8 ------------------------";
        for suffix in ["\n", "\nafter\n"] {
            let input = format!("before\n{marker}{suffix}");
            assert_eq!(
                remaining(&input, "##", false, true),
                vec![(1, "before".into())]
            );
        }
        let nonmarkers = [
            format!("{marker}\r\n"),
            marker.to_string(),
            format!(" {marker}\n"),
            format!("{marker} extra\n"),
            format!("{marker} \n"),
            "# ------------------------ >8 ------------------------\n".to_string(),
            "##  ------------------------ >8 ------------------------\n".to_string(),
            "## ------------------------ >8 -----------------------\n".to_string(),
        ];
        for line in nonmarkers {
            let input = format!("before\n{line}");
            assert_eq!(remaining(&input, "##", false, true).len(), 2, "{line:?}");
        }
        assert_eq!(
            remaining(&format!("{marker}\r\nafter\n"), "##", true, true),
            vec![(2, "after".into())],
            "a CRLF marker remains eligible for comment stripping"
        );
        assert!(
            remaining(
                "☂ ------------------------ >8 ------------------------\n",
                "☂",
                false,
                true
            )
            .is_empty()
        );
    }

    #[test]
    fn line_splitting_matches_original_normalization_for_all_short_inputs() {
        // Compare with the original API's replace, single trailing-LF removal and split.
        for len in 0..=6 {
            for mut sequence in 0..4_usize.pow(len) {
                let mut input = String::new();
                for _ in 0..len {
                    input.push(['x', '\r', '\n', 'あ'][sequence % 4]);
                    sequence /= 4;
                }
                let normalized = input.replace("\r\n", "\n");
                let content = normalized.strip_suffix('\n').unwrap_or(&normalized);
                let expected: Vec<_> = content.split('\n').collect();
                let lines = input_lines(&input);
                let actual: Vec<_> = lines.iter().map(|line| line.text()).collect();
                assert_eq!(actual, expected, "input={input:?}");
            }
        }
    }

    #[test]
    fn disabling_both_filters_matches_raw_lint_including_messages_and_severities() {
        let config = Config::default();
        for input in [
            "",
            "\n",
            "# note\nfeat: change\n",
            "feat: change\r\n\r\nbody \r\n",
            "feat: change\n# ------------------------ >8 ------------------------\ndiff\r",
            "feat: change\n\n\n",
        ] {
            let describe = |diagnostics: Vec<Diagnostic>| {
                diagnostics
                    .into_iter()
                    .map(|d| (d.line, d.rule, d.severity, d.message))
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                describe(lint(input, &config)),
                describe(lint_filtered(input, &config, "#", false, false)),
                "input={input:?}"
            );
        }
        assert_eq!(rules("# note\nfeat: change")[0].1, "header-format");
    }

    #[test]
    fn all_removed_lines_get_a_distinct_header_error_unless_the_rule_is_disabled() {
        let config = Config::default();
        let ordinary_empty = lint_filtered("", &config, "#", true, true);
        assert_eq!(ordinary_empty.len(), 1);
        assert_eq!(ordinary_empty[0].line, 1);
        assert_eq!(ordinary_empty[0].rule, "header-format");
        assert!(!ordinary_empty[0].message.contains("filtering"));
        for input in [
            "# comment",
            "# comment\n# another\n",
            "# ------------------------ >8 ------------------------\nafter\n",
        ] {
            let diagnostics = lint_filtered(input, &config, "#", true, true);
            assert_eq!(diagnostics.len(), 1, "{input:?}");
            assert_eq!(
                (diagnostics[0].line, diagnostics[0].rule),
                (1, "header-format")
            );
            assert!(
                diagnostics[0]
                    .message
                    .contains("all lines were removed by filtering")
            );
        }
        let cut_only = lint_filtered(
            "# ------------------------ >8 ------------------------\n",
            &config,
            "#",
            false,
            true,
        );
        assert_eq!((cut_only[0].line, cut_only[0].rule), (1, "header-format"));
        assert!(
            cut_only[0]
                .message
                .contains("all lines were removed by filtering")
        );
        let warning = Config::parse(
            r#"{ "version": 1, "rules": { "header-format": { "severity": "warning" } } }"#,
        )
        .unwrap();
        assert_eq!(
            lint_filtered("# comment\n", &warning, "#", true, true)[0].severity,
            Severity::Warning
        );
        let disabled = Config::parse(
            r#"{ "version": 1, "rules": { "header-format": { "enabled": false } } }"#,
        )
        .unwrap();
        assert!(lint_filtered("# comment\n", &disabled, "#", true, true).is_empty());
        let remaining_empty = lint_filtered("# comment\n\n", &config, "#", true, true);
        assert_eq!(remaining_empty[0].line, 2);
        assert!(!remaining_empty[0].message.contains("filtering"));
    }

    #[test]
    fn filtered_structure_uses_retained_lines_without_skipping_or_inventing_blanks() {
        assert!(filtered_rules("# intro\nfeat: change\n# separator\n\n# body\nbody\n# footer separator\n\n# footer\nRefs: value\n# end\n").is_empty());
        assert_eq!(
            filtered_rules("# intro\n\nfeat: change\n"),
            vec![
                (2, "header-format", Severity::Error),
                (3, "section-separator", Severity::Error)
            ]
        );
        assert_eq!(
            filtered_rules("feat: change\n# note\nbody\n"),
            vec![(3, "section-separator", Severity::Error)]
        );
        assert_eq!(
            filtered_rules("feat: change\n\n# note\n\nbody\n"),
            vec![(4, "section-separator", Severity::Error)]
        );
        assert_eq!(
            filtered_rules("feat: change\n\nbody\n# note\nSigned-off-by: name\n"),
            vec![(5, "section-separator", Severity::Error)]
        );
        assert_eq!(
            filtered_rules("feat: change\n\n# note\nRefs:#123\n"),
            vec![(4, "trailer-format", Severity::Error)]
        );
        assert!(filtered_rules("feat: change\n# only remaining line is the header\n").is_empty());
    }

    #[test]
    fn all_header_rules_report_the_original_header_line() {
        let config = Config::parse(
            r#"{ "version": 1, "conventional": { "scope-required": true, "allowed-scopes": ["cli"] } }"#,
        )
        .unwrap();
        let cases = [
            ("bad", "header-format"),
            (" feat: change", "header-trim"),
            ("other: change", "type-enum"),
            ("Feat: change", "type-case"),
            ("feat: change", "scope-required"),
            ("feat(other): change", "scope-enum"),
            ("feat: ", "subject-empty"),
            ("feat: change.", "subject-full-stop"),
            ("feat: \u{202e}change", "control-character"),
        ];
        for (header, rule) in cases {
            let diagnostics = lint_filtered(
                &format!("# first\n# second\n{header}\n"),
                &config,
                "#",
                true,
                true,
            );
            assert!(
                diagnostics.iter().any(|d| d.line == 3 && d.rule == rule),
                "header={header:?}, rule={rule}: {diagnostics:?}"
            );
        }
        for (length, severity) in [(45, Severity::Warning), (67, Severity::Error)] {
            let input = format!("# ignored\nfeat: {}\n", "x".repeat(length));
            let diagnostics = lint_filtered(&input, &config, "#", true, true);
            assert!(
                diagnostics
                    .iter()
                    .any(|d| (d.line, d.rule, d.severity) == (2, "header-max-width", severity))
            );
        }
    }

    #[test]
    fn body_footer_and_separator_diagnostics_retain_original_locations_and_order() {
        let config = Config::parse(
            r#"{ "version": 1, "rules": { "subject-full-stop": { "severity": "warning" } } }"#,
        )
        .unwrap();
        let input = format!(
            "# intro\nFeat: change.\n# before body\n{} \t\n# before footer\nRefs: {} \n",
            "x".repeat(73),
            "x".repeat(73)
        );
        let diagnostics = lint_filtered(&input, &config, "#", true, true);
        let actual: Vec<_> = diagnostics
            .iter()
            .map(|d| (d.line, d.rule, d.severity))
            .collect();
        assert_eq!(
            actual,
            vec![
                (2, "subject-full-stop", Severity::Warning),
                (2, "type-case", Severity::Error),
                (4, "body-max-width", Severity::Error),
                (4, "control-character", Severity::Error),
                (4, "line-trailing-whitespace", Severity::Error),
                (4, "section-separator", Severity::Error),
                (6, "body-max-width", Severity::Error),
                (6, "line-trailing-whitespace", Severity::Error),
            ]
        );
    }

    #[test]
    fn filtered_width_uses_configured_unicode_columns_and_severity() {
        let config = Config::parse(
            r#"{ "version": 1, "display-width": { "ambiguous-width": 2 },
                 "rules": { "header-max-width": { "thresholds": [{ "limit": 8, "severity": "warning" }] } } }"#,
        )
        .unwrap();
        let diagnostics = lint_filtered("# ignored\nfeat: “”\n", &config, "#", true, true);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(
            (
                diagnostics[0].line,
                diagnostics[0].rule,
                diagnostics[0].severity
            ),
            (2, "header-max-width", Severity::Warning)
        );
        assert_eq!(diagnostics[0].message, "display width 10 exceeds 8");
        assert!(lint_filtered("# ignored\nfeat: 👩‍💻\n", &config, "#", true, true).is_empty());
    }

    #[test]
    fn filtered_crlf_normalization_preserves_standalone_cr_and_original_positions() {
        let diagnostics =
            filtered_rules("# comment\r\nfeat: change\r\n\r\n# comment\r\nbody\r\nother\r");
        assert_eq!(
            diagnostics,
            vec![
                (6, "control-character", Severity::Error),
                (6, "line-trailing-whitespace", Severity::Error),
            ]
        );
    }

    #[test]
    fn parses_header_and_breaking_change() {
        assert!(rules("feat!: change API\n\nBREAKING CHANGE: reason\n").is_empty());
        assert!(rules("feat(api)!: change API").is_empty());
        assert_eq!(rules("feat:subject")[0].1, "header-format");
        assert!(rules("feat: ").iter().any(|d| d.1 == "subject-empty"));
        assert_eq!(rules("feat:  subject")[0].1, "header-format");
    }

    #[test]
    fn footer_candidate_and_separators_are_checked() {
        assert_eq!(
            rules("feat: change\n\nRefs:#123"),
            vec![(3, "trailer-format", Severity::Error)]
        );
        assert_eq!(
            rules("feat: change\nbody\nRefs: value"),
            vec![(2, "section-separator", Severity::Error)]
        );
        assert!(rules("feat: change\n\nbody\n\nRefs: value\ncontinued").is_empty());
    }

    #[test]
    fn display_width_thresholds_use_columns() {
        let warning = format!("feat: {}", "あ".repeat(23));
        assert_eq!(
            rules(&warning),
            vec![(1, "header-max-width", Severity::Warning)]
        );
        let error = format!("feat: {}", "あ".repeat(34));
        assert_eq!(
            rules(&error),
            vec![(1, "header-max-width", Severity::Error)]
        );
    }

    #[test]
    fn crlf_matches_lf_and_controls_are_reported() {
        let lf = "feat: change\n\nbody \n";
        assert_eq!(rules(lf), rules(&lf.replace('\n', "\r\n")));
        assert!(
            rules("feat: change\u{202e}")
                .iter()
                .any(|d| d.1 == "control-character")
        );
        assert!(
            rules("feat: change\r")
                .iter()
                .any(|d| d.1 == "control-character")
        );
    }

    #[test]
    fn malformed_header_does_not_run_component_rules() {
        assert_eq!(
            rules("FIX:bad."),
            vec![(1, "header-format", Severity::Error)]
        );
    }

    #[test]
    fn malformed_trailer_like_lines_can_be_part_of_a_multiline_value() {
        assert!(rules("feat: change\n\nOther: value\nOther:#123\nmore").is_empty());
        assert!(rules("feat: change\n\nbody\nOther:#123").is_empty());
    }

    #[test]
    fn non_ascii_and_punctuation_tokens_remain_body() {
        assert!(rules("feat: change\n\nレビュー: 完了\nreviewed_by: name").is_empty());
        assert!(rules("feat: change\n\nレビュー:値").is_empty());
    }

    #[test]
    fn body_and_trailer_width_rules_have_independent_defaults() {
        let body = format!("feat: change\n\n{}", "x".repeat(73));
        assert_eq!(rules(&body), vec![(3, "body-max-width", Severity::Error)]);
        let trailer = format!("feat: change\n\nRefs: {}", "x".repeat(95));
        assert_eq!(
            rules(&trailer),
            vec![(3, "trailer-max-width", Severity::Warning)]
        );
    }

    #[test]
    fn scope_rules_match_unicode_and_allow_explicit_disabling() {
        let config = Config::parse(
            r#"{ "version": 1, "conventional": { "scope-required": true, "allowed-scopes": ["日本語"] } }"#,
        )
        .unwrap();
        assert!(lint("feat(日本語): change", &config).is_empty());
        assert_eq!(lint("feat: change", &config)[0].rule, "scope-required");
        assert_eq!(lint("feat(日本): change", &config)[0].rule, "scope-enum");
    }

    #[test]
    fn unicode_width_data_and_string_algorithm_are_pinned() {
        assert_eq!(unicode_width::UNICODE_VERSION, (17, 0, 0));
        let config = Config::parse(
            r#"{ "version": 1, "display-width": { "ambiguous-width": 2 },
                 "rules": { "header-max-width": { "thresholds": [{ "limit": 8, "severity": "error" }] } } }"#,
        )
        .unwrap();
        assert_eq!(config.ambiguous_width, 2);
        assert_eq!("feat: “”".width_cjk(), 10);
        assert!(
            lint("feat: “”", &config)
                .iter()
                .any(|d| d.rule == "header-max-width")
        );
        assert!(lint("feat: 👩‍💻", &config).is_empty());
    }
}
