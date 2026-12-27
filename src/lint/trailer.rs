use crate::config::valid_trailer_key;
use crate::input::Line;

use super::{is_blank_line, is_git_space, starts_with_git_space};

const CHERRY_PICK_PREFIX: &str = "(cherry picked from commit ";
const BUILTIN_KNOWN_KEYS: &[&str] = &[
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
];

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Trailer<'a> {
    pub key: &'a str,
    pub separator: &'a str,
    pub first_value: &'a str,
    // Complete continuation lines, including their leading whitespace.
    pub continuation_values: Vec<&'a str>,
}

impl Trailer<'_> {
    pub fn valid_separator(&self) -> bool {
        valid_separator(self.separator, self.first_value)
    }

    pub fn has_empty_value(&self) -> bool {
        self.continuation_values.is_empty() && self.first_value.chars().all(is_git_space)
    }
}

// A line classified as part of a trailer block, not necessarily a trailer itself.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum TrailerLine<'a> {
    Start(Trailer<'a>),
    // Cherry-pick lines anchor mixed paragraphs but are exempt from Trailer rules.
    CherryPick,
    CherryPickContinuation,
    Continuation,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct BreakingFooter<'a> {
    pub index: usize,
    pub key: &'a str,
    pub separator: &'a str,
    pub value: &'a str,
    pub end: usize,
}

impl BreakingFooter<'_> {
    pub fn valid_separator(&self) -> bool {
        valid_separator(self.separator, self.value)
    }
}

// Indices refer to the filtered input, not original line numbers. Each entry in
// trailer_lines corresponds to an input line; None includes unconsumed prose.
pub(super) struct Recognition<'a> {
    pub first_content: usize,
    pub first_trailer_line: Option<usize>,
    pub trailer_lines: Vec<Option<TrailerLine<'a>>>,
    pub breaking_footers: Vec<BreakingFooter<'a>>,
    pub breaking_lines: Vec<bool>,
    pub footer_sequence_lines: Vec<bool>,
}

fn starts_with_http_url_prefix(line: &str) -> bool {
    ["http://", "https://"].into_iter().any(|prefix| {
        line.get(..prefix.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
    })
}

fn trailer_start(line: &str) -> Option<Trailer<'_>> {
    if starts_with_http_url_prefix(line) {
        return None;
    }
    let colon = line.find(':')?;
    let key = line[..colon].trim_end_matches([' ', '\t']);
    if !valid_trailer_key(key) || key.eq_ignore_ascii_case("BREAKING-CHANGE") {
        return None;
    }
    Some(Trailer {
        key,
        separator: &line[key.len()..=colon],
        first_value: &line[colon + 1..],
        continuation_values: Vec::new(),
    })
}

fn breaking_footer(line: &str, index: usize) -> Option<BreakingFooter<'_>> {
    let key = ["BREAKING CHANGE", "BREAKING-CHANGE"]
        .into_iter()
        .find(|key| line.starts_with(key))?;
    let rest = line.strip_prefix(key)?;
    let delimiter = rest.trim_start_matches([' ', '\t']);
    if !delimiter.starts_with(':') {
        return None;
    }
    let colon = rest.len() - delimiter.len();
    Some(BreakingFooter {
        index,
        key: &line[..key.len()],
        separator: &rest[..=colon],
        value: &rest[colon + 1..],
        end: index + 1,
    })
}

fn general_footer(line: &str) -> bool {
    let len = line
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-')
        .count();
    len > 0 && (line[len..].starts_with(": ") || line[len..].starts_with(" #"))
}

fn is_known_key(key: &str, additional: &[&str]) -> bool {
    BUILTIN_KNOWN_KEYS
        .iter()
        .copied()
        .chain(additional.iter().copied())
        .any(|known| key.eq_ignore_ascii_case(known))
}

// A mixed block needs a known anchor and at least one start per four
// non-continuation lines.
const MIXED_BLOCK_RATIO: usize = 4;

pub(super) fn recognize<'a>(lines: &[Line<'a>], known_keys: &[&str]) -> Option<Recognition<'a>> {
    let blank = |i: usize| is_blank_line(lines[i].text());
    let first = (1..lines.len()).find(|&i| !blank(i))?;
    let end = (first..lines.len()).rfind(|&i| !blank(i))? + 1;
    let start = (first..end).rfind(|&i| blank(i)).map_or(first, |i| i + 1);
    let mut trailer_lines: Vec<Option<TrailerLine<'a>>> = (0..lines.len()).map(|_| None).collect();
    let first_trailer_line = if first > 1 {
        classify_block(lines, start..end, known_keys, &mut trailer_lines)
    } else {
        None
    };
    let mut breaking_footers: Vec<BreakingFooter<'a>> = Vec::new();
    let mut breaking_lines = vec![false; lines.len()];
    let mut footer_sequence_lines = vec![false; lines.len()];
    let mut active_breaking_footer: Option<usize> = None;
    let mut in_sequence = false;
    let mut in_general_value = false;
    if first > 1 {
        for i in first..end {
            let text = lines[i].text();
            if let Some(trailer_line) = &trailer_lines[i] {
                active_breaking_footer = None;
                match trailer_line {
                    TrailerLine::Start(_) => in_general_value = general_footer(text),
                    TrailerLine::CherryPick => in_general_value = false,
                    TrailerLine::CherryPickContinuation | TrailerLine::Continuation => {}
                }
                in_sequence = true;
                continue;
            }
            let breaking_footer = breaking_footer(text, i);
            let general = general_footer(text);
            if let Some(breaking_footer) = breaking_footer.filter(|_| {
                active_breaking_footer.is_some() || in_sequence || i == first || blank(i - 1)
            }) {
                active_breaking_footer = Some(breaking_footers.len());
                in_general_value = false;
                breaking_footers.push(breaking_footer);
                breaking_lines[i] = true;
                footer_sequence_lines[i] = true;
                in_sequence = true;
            } else if general
                && (active_breaking_footer.is_some() || in_sequence || i == first || blank(i - 1))
            {
                active_breaking_footer = None;
                in_general_value = true;
                footer_sequence_lines[i] = true;
                in_sequence = true;
            } else if let Some(footer_index) = active_breaking_footer {
                breaking_lines[i] = true;
                footer_sequence_lines[i] = true;
                breaking_footers[footer_index].end = i + 1;
            } else if in_general_value {
                footer_sequence_lines[i] = true;
            } else {
                in_general_value = false;
                in_sequence = false;
            }
        }
    }
    Some(Recognition {
        first_content: first,
        first_trailer_line,
        trailer_lines,
        breaking_footers,
        breaking_lines,
        footer_sequence_lines,
    })
}

fn classify_block<'a>(
    lines: &[Line<'a>],
    block: std::ops::Range<usize>,
    known_keys: &[&str],
    trailer_lines: &mut [Option<TrailerLine<'a>>],
) -> Option<usize> {
    let mut first_trailer_line = None;
    let mut starts = 0;
    let mut unconsumed = 0;
    let mut known = false;
    enum Continuation {
        None,
        CherryPick,
        Trailer(usize),
    }
    let mut continuation = Continuation::None;
    for i in block {
        let text = lines[i].text();
        if text.starts_with(CHERRY_PICK_PREFIX) {
            starts += 1;
            first_trailer_line.get_or_insert(i);
            known = true;
            trailer_lines[i] = Some(TrailerLine::CherryPick);
            continuation = Continuation::CherryPick;
        } else if let Some(trailer) = trailer_start(text) {
            starts += 1;
            first_trailer_line.get_or_insert(i);
            known |= is_known_key(trailer.key, known_keys);
            trailer_lines[i] = Some(TrailerLine::Start(trailer));
            continuation = Continuation::Trailer(i);
        } else if !matches!(continuation, Continuation::None) && starts_with_git_space(text) {
            if let Continuation::Trailer(start) = continuation
                && let Some(TrailerLine::Start(trailer)) = &mut trailer_lines[start]
            {
                trailer.continuation_values.push(text);
                trailer_lines[i] = Some(TrailerLine::Continuation);
            } else {
                trailer_lines[i] = Some(TrailerLine::CherryPickContinuation);
            }
        } else {
            unconsumed += 1;
            continuation = Continuation::None;
        }
    }
    if starts != 0
        && (unconsumed == 0 || (known && starts * MIXED_BLOCK_RATIO >= starts + unconsumed))
    {
        first_trailer_line
    } else {
        trailer_lines.fill_with(|| None);
        None
    }
}

fn valid_separator(separator: &str, value: &str) -> bool {
    separator == ":" && (value.is_empty() || value.starts_with(' '))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{filtered_lines, input_lines};

    #[test]
    fn recognized_indices_resolve_to_original_lines_after_filtering() {
        let input = "feat: change\n# comment\n\nprose\n# another\nRefs: value\n continuation\n";
        let lines = filtered_lines(input, "#", true, false);
        let result = recognize(&lines, &[]).unwrap();
        let index = result.first_trailer_line.unwrap();
        assert_eq!(lines[index].number, 6);
        assert_eq!(lines[index].text(), "Refs: value");
        let Some(TrailerLine::Start(trailer)) = &result.trailer_lines[index] else {
            panic!("expected a trailer start");
        };
        assert_eq!(trailer.key, "Refs");
        assert_eq!(trailer.first_value, " value");
        assert_eq!(trailer.continuation_values, vec![" continuation"]);
    }

    #[test]
    fn retains_original_trailer_parts_and_multiline_values_in_mixed_prose() {
        let input = "feat: change\n\nprose\nsIgNeD-oFf-bY \t: Alice\n more\n\tand more\nRefs:\n";
        let lines = input_lines(input);
        let result = recognize(&lines, &[]).unwrap();
        assert_eq!(result.first_content, 2);
        assert_eq!(result.first_trailer_line, Some(3));
        assert_eq!(result.trailer_lines[2], None);
        assert_eq!(
            result.trailer_lines[3],
            Some(TrailerLine::Start(Trailer {
                key: "sIgNeD-oFf-bY",
                separator: " \t:",
                first_value: " Alice",
                continuation_values: vec![" more", "\tand more"],
            }))
        );
        assert_eq!(result.trailer_lines[4], Some(TrailerLine::Continuation));
        assert_eq!(result.trailer_lines[5], Some(TrailerLine::Continuation));
        assert_eq!(
            result.trailer_lines[6],
            Some(TrailerLine::Start(Trailer {
                key: "Refs",
                separator: ":",
                first_value: "",
                continuation_values: vec![],
            }))
        );
    }

    #[test]
    fn retains_breaking_footers_and_does_not_classify_their_explanation_as_trailers() {
        let input = "feat: change\n\nBREAKING CHANGE  : detail\nRefs: prose\n\nBREAKING CHANGE:\n";
        let lines = input_lines(input);
        let result = recognize(&lines, &[]).unwrap();
        assert_eq!(
            result.breaking_footers,
            vec![
                BreakingFooter {
                    index: 2,
                    key: "BREAKING CHANGE",
                    separator: "  :",
                    value: " detail",
                    end: 3,
                },
                BreakingFooter {
                    index: 5,
                    key: "BREAKING CHANGE",
                    separator: ":",
                    value: "",
                    end: 6,
                },
            ]
        );
        assert!(result.trailer_lines.iter().all(Option::is_none));
    }

    #[test]
    fn retains_an_empty_first_value_followed_by_continuations() {
        let lines = input_lines("feat: change\n\nRefs:\n first\n second\n");
        let result = recognize(&lines, &[]).unwrap();
        assert_eq!(
            result.trailer_lines[2],
            Some(TrailerLine::Start(Trailer {
                key: "Refs",
                separator: ":",
                first_value: "",
                continuation_values: vec![" first", " second"],
            }))
        );
    }

    #[test]
    fn rejects_unknown_mixed_paragraph() {
        let lines = input_lines("feat: change\n\nprose\nUnknown: value\n continuation\n");
        let result = recognize(&lines, &[]).unwrap();
        assert_eq!(result.first_trailer_line, None);
        assert!(result.trailer_lines.iter().all(Option::is_none));
    }

    #[test]
    fn cherry_pick_continuations_do_not_extend_the_previous_trailer() {
        let lines = input_lines(
            "feat: change\n\nRefs: value\n(cherry picked from commit abc)\n continuation\n",
        );
        let result = recognize(&lines, &[]).unwrap();
        assert_eq!(
            result.trailer_lines[2],
            Some(TrailerLine::Start(Trailer {
                key: "Refs",
                separator: ":",
                first_value: " value",
                continuation_values: vec![],
            }))
        );
        assert_eq!(result.trailer_lines[3], Some(TrailerLine::CherryPick));
        assert_eq!(
            result.trailer_lines[4],
            Some(TrailerLine::CherryPickContinuation)
        );
    }
}
