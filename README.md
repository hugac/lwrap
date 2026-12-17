# lwrap

Wrap fixed-width text without splitting words. Reads a file (or `-` for stdin), writes the wrapped block to stdout.

## Quick start

```sh
cargo run --quiet -- notes.txt --width 72
```

Sample input:

```text
The quick brown fox jumps over the lazy dog while the terminal stays narrow.
```

Sample output at width 32:

```text
The quick brown fox jumps over
the lazy dog while the terminal
stays narrow.
```

## Flags

| Flag | Default | Behaviour |
| --- | --- | --- |
| `-w, --width <N>` | `72` | Target line width. Must be at least 1. |
| `-b, --break-long-words` | off | Split words longer than `N` instead of letting them overflow. |
| `-s, --stats` | off | Write input/output line counts and max width to stderr. |
| `-h, --help` | | Print usage. |
| `-V, --version` | | Print version. |
| `<FILE>` | | Input file. Use `-` to read stdin. |

`--width=N` is also accepted.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Wrapped successfully. |
| `2` | Usage error, unreadable file, or invalid width. |

## Behaviour

Whitespace between words is collapsed to one space. Blank input lines are preserved. Long words overflow by default; add `--break-long-words` to cut them into width-sized chunks. The wrapper does not reflow indentation or tabs.

## Tests

```sh
cargo test
```

`cargo check --all-targets` is the quick compile gate.
