use crate::config::valid_trailer_key;
use crate::input::Line;

use super::{is_blank_line, starts_with_git_space};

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
    // Retain original spelling for future rules.
    pub key: &'a str,
    pub separator: &'a str,
    // The first value follows the colon; subsequent values are complete continuation lines.
    pub values: Vec<&'a str>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum TrailerLine<'a> {
    Start(Trailer<'a>),
    // Cherry-pick lines anchor mixed paragraphs but are exempt from Trailer rules.
    CherryPick,
    Continuation,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Heading<'a> {
    pub index: usize,
    #[allow(dead_code)]
    pub key: &'a str,
    pub separator: &'a str,
    pub value: &'a str,
}

pub(super) struct Recognition<'a> {
    pub first: usize,
    pub lines: Vec<Option<TrailerLine<'a>>>,
    pub headings: Vec<Heading<'a>>,
}

fn trailer_start(line: &str) -> Option<Trailer<'_>> {
    let colon = line.find(':')?;
    let key = line[..colon].trim_end_matches([' ', '\t']);
    if !valid_trailer_key(key) {
        return None;
    }
    Some(Trailer {
        key,
        separator: &line[key.len()..=colon],
        values: vec![&line[colon + 1..]],
    })
}

fn breaking_heading(line: &str, index: usize) -> Option<Heading<'_>> {
    const KEY: &str = "BREAKING CHANGE";
    let rest = line.strip_prefix(KEY)?;
    let delimiter = rest.trim_start_matches([' ', '\t']);
    if !delimiter.starts_with(':') {
        return None;
    }
    let colon = rest.len() - delimiter.len();
    Some(Heading {
        index,
        key: &line[..KEY.len()],
        separator: &rest[..=colon],
        value: &rest[colon + 1..],
    })
}

// The result uses indices into the filtered input, retaining borrowed source text.
pub(super) fn recognize<'a>(lines: &[Line<'a>], known_keys: &[String]) -> Option<Recognition<'a>> {
    let blank = |i: usize| is_blank_line(lines[i].text());
    let first = (1..lines.len()).find(|&i| !blank(i))?;
    let end = (first..lines.len()).rfind(|&i| !blank(i))? + 1;
    let start = (first..end).rfind(|&i| blank(i)).map_or(first, |i| i + 1);
    let headings: Vec<_> = (first..end)
        .filter(|&i| first > 1 && (i == first || blank(i - 1)))
        .filter_map(|i| breaking_heading(lines[i].text(), i))
        .collect();
    let mut trailer_lines: Vec<Option<TrailerLine<'a>>> =
        std::iter::repeat_with(|| None).take(lines.len()).collect();
    if first > 1 && !headings.iter().any(|heading| heading.index == start) {
        let mut starts = 0;
        let mut unconsumed = 0;
        let mut known = false;
        let mut continuing = false;
        let mut current_trailer = None;
        for i in start..end {
            let text = lines[i].text();
            if text.starts_with(CHERRY_PICK_PREFIX) {
                starts += 1;
                known = true;
                trailer_lines[i] = Some(TrailerLine::CherryPick);
                continuing = true;
                current_trailer = None;
            } else if let Some(trailer) = trailer_start(text) {
                starts += 1;
                known |= BUILTIN_KNOWN_KEYS
                    .iter()
                    .any(|known| trailer.key.eq_ignore_ascii_case(known))
                    || known_keys
                        .iter()
                        .any(|known| trailer.key.eq_ignore_ascii_case(known));
                trailer_lines[i] = Some(TrailerLine::Start(trailer));
                continuing = true;
                current_trailer = Some(i);
            } else if continuing && starts_with_git_space(text) {
                if let Some(start) = current_trailer
                    && let Some(TrailerLine::Start(trailer)) = &mut trailer_lines[start]
                {
                    trailer.values.push(text);
                }
                trailer_lines[i] = Some(TrailerLine::Continuation);
            } else {
                unconsumed += 1;
                continuing = false;
                current_trailer = None;
            }
        }
        if starts == 0 || (unconsumed != 0 && (!known || starts * 4 < starts + unconsumed)) {
            trailer_lines.iter_mut().for_each(|line| *line = None);
        }
    }
    Some(Recognition {
        first,
        lines: trailer_lines,
        headings,
    })
}

pub(super) fn valid_separator(separator: &str, value: &str) -> bool {
    separator == ":" && (value.is_empty() || value.starts_with(' '))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::input_lines;

    #[test]
    fn retains_original_trailer_parts_and_multiline_values_in_mixed_prose() {
        let input = "feat: change\n\nprose\nsIgNeD-oFf-bY \t: Alice\n more\n\tand more\nRefs:\n";
        let lines = input_lines(input);
        let result = recognize(&lines, &[]).unwrap();
        assert_eq!(result.first, 2);
        assert_eq!(result.lines[2], None);
        assert_eq!(
            result.lines[3],
            Some(TrailerLine::Start(Trailer {
                key: "sIgNeD-oFf-bY",
                separator: " \t:",
                values: vec![" Alice", " more", "\tand more"],
            }))
        );
        assert_eq!(result.lines[4], Some(TrailerLine::Continuation));
        assert_eq!(result.lines[5], Some(TrailerLine::Continuation));
        assert_eq!(
            result.lines[6],
            Some(TrailerLine::Start(Trailer {
                key: "Refs",
                separator: ":",
                values: vec![""],
            }))
        );
    }

    #[test]
    fn retains_breaking_headings_and_does_not_classify_their_explanation_as_trailers() {
        let input = "feat: change\n\nBREAKING CHANGE  : detail\nRefs: prose\n\nBREAKING CHANGE:\n";
        let lines = input_lines(input);
        let result = recognize(&lines, &[]).unwrap();
        assert_eq!(
            result.headings,
            vec![
                Heading {
                    index: 2,
                    key: "BREAKING CHANGE",
                    separator: "  :",
                    value: " detail"
                },
                Heading {
                    index: 5,
                    key: "BREAKING CHANGE",
                    separator: ":",
                    value: ""
                },
            ]
        );
        assert!(result.lines.iter().all(Option::is_none));
    }

    #[test]
    fn retains_an_empty_first_value_followed_by_continuations() {
        let lines = input_lines("feat: change\n\nRefs:\n first\n second\n");
        let result = recognize(&lines, &[]).unwrap();
        assert_eq!(
            result.lines[2],
            Some(TrailerLine::Start(Trailer {
                key: "Refs",
                separator: ":",
                values: vec!["", " first", " second"],
            }))
        );
    }

    #[test]
    fn rejects_unknown_mixed_paragraph_and_preserves_cherry_pick_continuations() {
        let lines = input_lines("feat: change\n\nprose\nUnknown: value\n continuation\n");
        let result = recognize(&lines, &[]).unwrap();
        assert!(result.lines.iter().all(Option::is_none));
        let lines = input_lines(
            "feat: change\n\nRefs: value\n(cherry picked from commit abc)\n continuation\n",
        );
        let result = recognize(&lines, &[]).unwrap();
        assert_eq!(
            result.lines[2],
            Some(TrailerLine::Start(Trailer {
                key: "Refs",
                separator: ":",
                values: vec![" value"],
            }))
        );
        assert_eq!(result.lines[3], Some(TrailerLine::CherryPick));
        assert_eq!(result.lines[4], Some(TrailerLine::Continuation));
    }
}
