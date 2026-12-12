#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Line<'a> {
    pub(crate) number: usize,
    pub(crate) offset: usize,
    // The raw text excludes LF but retains the CR of a CRLF ending.
    pub(crate) raw: &'a str,
    pub(crate) has_lf: bool,
}

impl<'a> Line<'a> {
    pub(crate) fn text(self) -> &'a str {
        if self.has_lf {
            self.raw.strip_suffix('\r').unwrap_or(self.raw)
        } else {
            self.raw
        }
    }
}

pub(crate) fn input_lines(input: &str) -> Vec<Line<'_>> {
    if input.is_empty() {
        return vec![Line {
            number: 1,
            offset: 0,
            raw: "",
            has_lf: false,
        }];
    }
    let mut offset = 0;
    input
        .split_inclusive('\n')
        .enumerate()
        .map(|(index, line)| {
            let start = offset;
            offset += line.len();
            Line {
                number: index + 1,
                offset: start,
                raw: line.strip_suffix('\n').unwrap_or(line),
                has_lf: line.ends_with('\n'),
            }
        })
        .collect()
}

pub(crate) fn filtered_lines<'a>(
    input: &'a str,
    comment_prefix: &str,
    strip_comments: bool,
    cut_scissors: bool,
) -> Vec<Line<'a>> {
    const SCISSORS: &str = " ------------------------ >8 ------------------------";
    let mut lines = input_lines(input);
    if cut_scissors
        && let Some(index) = lines
            .iter()
            .position(|line| line.has_lf && line.raw.strip_prefix(comment_prefix) == Some(SCISSORS))
    {
        lines.truncate(index);
    }
    if strip_comments {
        lines.retain(|line| !line.raw.starts_with(comment_prefix));
    }
    lines
}
