use lwrap::{render, wrap, WrapConfig};

#[test]
fn wraps_notes_paragraph() {
    let cfg = WrapConfig { width: 20, break_long_words: false };
    let got = wrap("keep the terminal narrow and readable", &cfg);
    assert_eq!(got.lines, vec!["keep the terminal", "narrow and readable"]);
}

#[test]
fn reports_line_counts_and_width() {
    let cfg = WrapConfig { width: 12, break_long_words: false };
    let got = wrap("alpha beta\ngamma", &cfg);
    assert_eq!(got.input_lines, 2);
    assert_eq!(got.output_lines, 2);
    assert_eq!(got.max_line_width, 10);
}

#[test]
fn renders_trailing_newline() {
    let cfg = WrapConfig { width: 20, break_long_words: false };
    let output = wrap("one two", &cfg);
    assert_eq!(render(&output), "one two\n");
}
