//! Fixed-width text wrapping for terminal notes and logs.

/// Wrapping behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WrapConfig {
    pub width: usize,
    pub break_long_words: bool,
}

impl Default for WrapConfig {
    fn default() -> Self {
        Self { width: 72, break_long_words: false }
    }
}

/// Result of a wrap pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapOutput {
    pub lines: Vec<String>,
    pub input_lines: usize,
    pub output_lines: usize,
    pub max_line_width: usize,
}

/// Wrap text at `config.width` columns.
pub fn wrap(input: &str, config: &WrapConfig) -> WrapOutput {
    let width = config.width.max(1);
    let mut lines = Vec::new();
    let mut input_lines = 0usize;
    for raw in input.split('\n') {
        input_lines += 1;
        if raw.trim().is_empty() {
            lines.push(String::new());
            continue;
        }
        wrap_line(raw, width, config.break_long_words, &mut lines);
    }
    if input.ends_with('\n') && lines.last().map_or(false, |line| line.is_empty()) {
        lines.pop();
    }
    let max_line_width = lines.iter().map(|line| line.chars().count()).max().unwrap_or(0);
    let output_lines = lines.len();
    WrapOutput { lines, input_lines, output_lines, max_line_width }
}

fn wrap_line(line: &str, width: usize, break_long_words: bool, out: &mut Vec<String>) {
    let mut current = String::new();
    for word in line.split_whitespace() {
        let word_width = word.chars().count();
        if break_long_words && word_width > width {
            if !current.is_empty() {
                out.push(current);
                current = String::new();
            }
            let mut chunk = String::new();
            for ch in word.chars() {
                if chunk.chars().count() == width {
                    out.push(chunk);
                    chunk = String::new();
                }
                chunk.push(ch);
            }
            if !chunk.is_empty() {
                current = chunk;
            }
            continue;
        }
        if current.is_empty() {
            current.push_str(word);
        } else if current.chars().count() + 1 + word_width <= width {
            current.push(' ');
            current.push_str(word);
        } else {
            out.push(current);
            current = word.to_string();
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
}

/// Render output as a newline-terminated block.
pub fn render(output: &WrapOutput) -> String {
    let mut text = output.lines.join("\n");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_between_words() {
        let cfg = WrapConfig { width: 12, break_long_words: false };
        let got = wrap("alpha beta gamma", &cfg);
        assert_eq!(got.lines, vec!["alpha beta", "gamma"]);
    }

    #[test]
    fn keeps_long_words_by_default() {
        let cfg = WrapConfig { width: 5, break_long_words: false };
        let got = wrap("tiny enormous", &cfg);
        assert_eq!(got.lines, vec!["tiny", "enormous"]);
    }

    #[test]
    fn splits_long_words_when_requested() {
        let cfg = WrapConfig { width: 4, break_long_words: true };
        let got = wrap("abcdefgh", &cfg);
        assert_eq!(got.lines, vec!["abcd", "efgh"]);
    }

    #[test]
    fn preserves_blank_lines() {
        let cfg = WrapConfig::default();
        let got = wrap("one\n\ntwo", &cfg);
        assert_eq!(got.lines, vec!["one", "", "two"]);
    }
}
