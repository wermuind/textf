#[derive(Clone, Copy, Debug)]
pub enum LineEnding { CR, LF, CRLF }

pub struct FormatOptions {
    pub line_ending: LineEnding,
    pub trim_trailing_whitespace: bool,
    pub insert_final_newline: bool,
}

pub fn format_content(input: &[u8], options: &FormatOptions) -> Vec<u8> {
    let lines = split_lines(input, options.trim_trailing_whitespace);
    join_lines(&lines, options.line_ending, options.insert_final_newline)
}

fn split_lines(input: &[u8], trim_trailing_whitespace: bool) -> Vec<&[u8]> {
    let mut content_end = input.len();
    while content_end > 0 && matches!(input[content_end - 1], b'\r' | b'\n') {
        content_end -= 1;
    }
    let mut i = 0;
    let mut line_start = 0;
    let mut lines = Vec::new();

    while i < content_end {
        let ch = input[i];
        if ch != b'\n' && ch != b'\r' {
            i += 1;
            continue;
        }
        let mut line_end = i;
        if trim_trailing_whitespace {
            while line_end > line_start && matches!(input[line_end - 1], b' ' | b'\t') {
                line_end -= 1;
            }
        }
        lines.push(&input[line_start..line_end]);

        i += 1;
        if ch == b'\r' && i < content_end && input[i] == b'\n' {
            i += 1;
        }
        line_start = i;
    }
    if trim_trailing_whitespace {
        while content_end > line_start && matches!(input[content_end - 1], b' ' | b'\t') {
            content_end -= 1;
        }
    }
    lines.push(&input[line_start..content_end]);
    lines
}

fn join_lines(lines: &[&[u8]], line_ending: LineEnding, insert_final_newline: bool) -> Vec<u8> {
    let ending: &[u8] = match line_ending {
        LineEnding::CR => b"\r",
        LineEnding::LF => b"\n",
        LineEnding::CRLF => b"\r\n",
    };
    let mut capacity = ending.len() * lines.len();
    for line in lines {
        capacity += line.len();
    }
    let mut result = Vec::with_capacity(capacity);
    for line in lines {
        result.extend_from_slice(line);
        result.extend_from_slice(ending);
    }
    if !insert_final_newline && !lines.is_empty() {
        result.truncate(result.len() - ending.len());
    }
    result
}
