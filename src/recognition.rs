use crate::input::Line;
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct Result {
    cc: Cc,
    git: Git,
}

#[derive(Serialize)]
struct Item {
    key: String,
    start_line: usize,
    continuation_lines: Vec<usize>,
}

#[derive(Serialize)]
struct Cc {
    items: Vec<Item>,
}

#[derive(Serialize)]
struct Git {
    candidate_lines: Vec<usize>,
    items: Vec<Item>,
    accepted_count: usize,
    total_count: usize,
    unconsumed_lines: Vec<usize>,
    recognized: bool,
}

pub(crate) fn recognize(lines: &[Line<'_>], keys: &[String]) -> Result {
    let lines = lines.get(2..).unwrap_or_default();
    let mut cc = Cc { items: Vec::new() };
    for line in lines {
        let text = line.text();
        let start = if text.starts_with("BREAKING CHANGE: ") {
            Some("BREAKING CHANGE")
        } else {
            let end = text
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'-')
                .count();
            let key = &text[..end];
            (key.split('-').all(|segment| {
                !segment.is_empty() && segment.bytes().all(|b| b.is_ascii_alphanumeric())
            }) && (text[end..].starts_with(": ") || text[end..].starts_with(" #")))
            .then_some(key)
        };
        if let Some(key) = start {
            cc.items.push(Item {
                key: key.to_owned(),
                start_line: line.number,
                continuation_lines: Vec::new(),
            });
        } else if let Some(item) = cc.items.last_mut() {
            item.continuation_lines.push(line.number);
        }
    }
    let end = lines
        .iter()
        .rposition(|line| !line.text().is_empty())
        .map_or(0, |i| i + 1);
    let start = lines[..end]
        .iter()
        .rposition(|line| line.text().is_empty())
        .map_or(0, |i| i + 1);
    let candidate = &lines[start..end];
    let mut git = Git {
        candidate_lines: candidate.iter().map(|line| line.number).collect(),
        items: Vec::new(),
        accepted_count: 0,
        total_count: candidate.len(),
        unconsumed_lines: Vec::new(),
        recognized: false,
    };
    let mut continuing = false;
    for line in candidate {
        let text = line.text();
        if continuing && commit_msg_lint::lint::starts_with_git_space(text) {
            git.items
                .last_mut()
                .unwrap()
                .continuation_lines
                .push(line.number);
            git.accepted_count += 1;
        } else if let Some((key, _)) = text.split_once(':').filter(|(key, _)| {
            keys.iter()
                .any(|registered| registered.eq_ignore_ascii_case(key))
        }) {
            git.items.push(Item {
                key: key.to_owned(),
                start_line: line.number,
                continuation_lines: Vec::new(),
            });
            git.accepted_count += 1;
            continuing = true;
        } else {
            git.unconsumed_lines.push(line.number);
            continuing = false;
        }
    }
    git.recognized = git.accepted_count > 0 && git.accepted_count >= git.total_count.div_ceil(4);
    Result { cc, git }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::input_lines;

    #[test]
    fn filtered_crlf_lines_keep_original_numbers_and_scissors_cut() {
        let input = "# comment\r\nfeat: change\r\n\r\n# another\r\nKey: value\r\n continuation\r\n# ------------------------ >8 ------------------------\nAfter: hidden\n";
        let lines = crate::input::filtered_lines(input, "#", true, true);
        let result = recognize(&lines, &["key".into()]);
        assert_eq!(
            serde_json::to_value(result).unwrap(),
            serde_json::json!({
                "cc":{"items":[{"key":"Key","start_line":5,"continuation_lines":[6]}]},
                "git":{"candidate_lines":[5,6],"items":[{"key":"Key","start_line":5,"continuation_lines":[6]}],"accepted_count":2,"total_count":2,"unconsumed_lines":[],"recognized":true}
            })
        );
    }

    #[test]
    fn terminal_newline_is_not_a_continuation_but_trailing_empty_line_is() {
        for (input, expected) in [("h\n\nKey: x\n", vec![]), ("h\n\nKey: x\n\n", vec![4])] {
            let result = recognize(&input_lines(input), &[]);
            assert_eq!(
                serde_json::to_value(result).unwrap()["cc"]["items"][0]["continuation_lines"],
                serde_json::json!(expected)
            );
        }
    }

    #[test]
    fn cc_separator_is_detected_before_other_separators_in_the_value() {
        let input = "h\n\nRefs #issue: detail\nKey: value #reference\n";
        let result = recognize(&input_lines(input), &[]);
        assert_eq!(
            serde_json::to_value(result).unwrap()["cc"],
            serde_json::json!({"items":[
                {"key":"Refs","start_line":3,"continuation_lines":[]},
                {"key":"Key","start_line":4,"continuation_lines":[]}
            ]})
        );
    }

    #[test]
    fn empty_registrations_and_absent_candidates_are_reported() {
        for (input, expected) in [
            (
                "h\n\nUnknown: value\n",
                serde_json::json!({"candidate_lines":[3],"items":[],"accepted_count":0,"total_count":1,"unconsumed_lines":[3],"recognized":false}),
            ),
            (
                "h\n\n\n",
                serde_json::json!({"candidate_lines":[],"items":[],"accepted_count":0,"total_count":0,"unconsumed_lines":[],"recognized":false}),
            ),
            (
                "h\n",
                serde_json::json!({"candidate_lines":[],"items":[],"accepted_count":0,"total_count":0,"unconsumed_lines":[],"recognized":false}),
            ),
        ] {
            assert_eq!(
                serde_json::to_value(recognize(&input_lines(input), &[])).unwrap()["git"],
                expected
            );
        }
    }

    #[test]
    fn git_candidate_resumes_after_unmatched_lines_and_only_ascii_indent_continues() {
        let input = "h\n\nold: x\n\n unknown\nAck:\n \n\u{a0}text\n\tunknown\nACK:next\n\tmore\n\n";
        let result = recognize(&input_lines(input), &["ack".into()]);
        assert_eq!(
            serde_json::to_value(result).unwrap()["git"],
            serde_json::json!({
                "candidate_lines":[5,6,7,8,9,10,11],
                "items":[{"key":"Ack","start_line":6,"continuation_lines":[7]}, {"key":"ACK","start_line":10,"continuation_lines":[11]}],
                "accepted_count":4,"total_count":7,"unconsumed_lines":[5,8,9],"recognized":true
            })
        );
    }

    #[test]
    fn git_threshold_accepts_one_of_four_and_retains_rejected_one_of_five() {
        let keys = vec!["Ack".to_owned()];
        for (input, expected) in [
            (
                "h\n\nAck:\na\nb\nc\n",
                serde_json::json!({"candidate_lines":[3,4,5,6], "items":[{"key":"Ack", "start_line":3, "continuation_lines":[]}], "accepted_count":1, "total_count":4, "unconsumed_lines":[4,5,6], "recognized":true}),
            ),
            (
                "h\n\nAck:\na\nb\nc\nd\n",
                serde_json::json!({"candidate_lines":[3,4,5,6,7], "items":[{"key":"Ack", "start_line":3, "continuation_lines":[]}], "accepted_count":1, "total_count":5, "unconsumed_lines":[4,5,6,7], "recognized":false}),
            ),
        ] {
            assert_eq!(
                serde_json::to_value(recognize(&input_lines(input), &keys)).unwrap()["git"],
                expected
            );
        }
    }

    #[test]
    fn cc_starts_require_exact_keys_and_separators_but_allow_empty_values() {
        let input = "header\nreserved\nKey: \nRefs #\nBREAKING CHANGE: \nBad--key: x\n-leading: x\nend-: x\nOther:\tvalue\nBREAKING CHANGE #x\nIndented: value\n Key: value\n";
        let result = recognize(&input_lines(input), &[]);
        assert_eq!(
            serde_json::to_value(result).unwrap()["cc"],
            serde_json::json!({"items":[
                {"key":"Key", "start_line":3, "continuation_lines":[]},
                {"key":"Refs", "start_line":4, "continuation_lines":[]},
                {"key":"BREAKING CHANGE", "start_line":5, "continuation_lines":[6,7,8,9,10]},
                {"key":"Indented", "start_line":11, "continuation_lines":[12]}
            ]})
        );
    }

    #[test]
    fn shared_start_has_independent_continuations_and_unconsumed_lines() {
        let input = "feat: change\n\nReviewed-by: person\n\tcontinued\nunknown text\n";
        let result = recognize(&input_lines(input), &["reviewed-BY".into()]);
        assert_eq!(
            serde_json::to_value(result).unwrap(),
            serde_json::json!({
                "cc": {"items":[{"key":"Reviewed-by", "start_line":3, "continuation_lines":[4,5]}]},
                "git": {"candidate_lines":[3,4,5], "items":[{"key":"Reviewed-by", "start_line":3, "continuation_lines":[4]}], "accepted_count":2, "total_count":3, "unconsumed_lines":[5], "recognized":true}
            })
        );
    }

    #[test]
    fn cc_footer_and_git_trailer_coexist_without_hiding_either() {
        let input = "feat: change\n\nRefs #4908\n\nCo-authored-by: someone\n";
        let result = recognize(&input_lines(input), &["Co-authored-by".into()]);
        assert_eq!(
            serde_json::to_value(result).unwrap(),
            serde_json::json!({
                "cc": {"items": [
                    {"key":"Refs", "start_line":3, "continuation_lines":[4]},
                    {"key":"Co-authored-by", "start_line":5, "continuation_lines":[]}
                ]},
                "git": {"candidate_lines":[5], "items":[
                    {"key":"Co-authored-by", "start_line":5, "continuation_lines":[]}
                ], "accepted_count":1, "total_count":1, "unconsumed_lines":[], "recognized":true}
            })
        );
    }
}
