use std::env;
use std::fs;
use std::io::{self, Read};
use std::process;

use lwrap::{render, wrap, WrapConfig};

const USAGE: &str = "lwrap - wrap fixed-width text without breaking words\n\nUsage:\n  lwrap [OPTIONS] <FILE>\n\nOptions:\n  -w, --width <N>        target line width (default 72)\n  -b, --break-long-words split words longer than the width\n  -s, --stats            print line statistics to stderr\n  -h, --help             show this help\n  -V, --version          show version\n";

fn main() {
    match run(env::args().skip(1).collect()) {
        Ok(code) => process::exit(code),
        Err(message) => {
            eprintln!("lwrap: {message}");
            process::exit(2);
        }
    }
}

fn run(args: Vec<String>) -> Result<i32, String> {
    let mut width = 72usize;
    let mut break_long_words = false;
    let mut stats = false;
    let mut path: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{}", USAGE);
                return Ok(0);
            }
            "-V" | "--version" => {
                println!("lwrap {}", env!("CARGO_PKG_VERSION"));
                return Ok(0);
            }
            "-b" | "--break-long-words" => break_long_words = true,
            "-s" | "--stats" => stats = true,
            "-w" | "--width" => {
                i += 1;
                let raw = args.get(i).ok_or_else(|| "missing value for --width".to_string())?;
                width = parse_width(raw.as_str())?;
            }
            _ if arg.starts_with("--width=") => {
                width = parse_width(&arg["--width=".len()..])?;
            }
            _ if arg.starts_with('-') && arg.as_str() != "-" => {
                return Err(format!("unknown option: {arg}"));
            }
            _ => {
                if path.is_some() {
                    return Err("expected exactly one input file".to_string());
                }
                path = Some(arg.to_string());
            }
        }
        i += 1;
    }
    let path = path.ok_or_else(|| "missing input file".to_string())?;
    let input = read_input(&path)?;
    let config = WrapConfig { width, break_long_words };
    let output = wrap(&input, &config);
    print!("{}", render(&output));
    if stats {
        eprintln!(
            "lines: {} -> {}; max width: {}; target: {}",
            output.input_lines, output.output_lines, output.max_line_width, width
        );
    }
    Ok(0)
}

fn parse_width(raw: &str) -> Result<usize, String> {
    let value: usize = raw.parse().map_err(|_| format!("invalid width: {raw}"))?;
    if value == 0 {
        return Err("width must be greater than zero".to_string());
    }
    Ok(value)
}

fn read_input(path: &str) -> Result<String, String> {
    if path == "-" {
        let mut text = String::new();
        io::stdin()
            .read_to_string(&mut text)
            .map_err(|err| format!("stdin: {err}"))?;
        return Ok(text);
    }
    fs::read_to_string(path).map_err(|err| format!("{path}: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_width_value() {
        assert_eq!(parse_width("19").unwrap(), 19);
    }

    #[test]
    fn rejects_zero_width() {
        assert!(parse_width("0").is_err());
    }
}
