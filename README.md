# weifmt

A small Rust command line tool for turning raw wei values into exact ether strings. It works with integer math only, so values like `1` wei stay readable and no float rounding sneaks in.

## Quick start

Build the binary:

```sh
cargo build --release
```

Run it with a wei amount:

```sh
cargo run -- 1234500000000000000
```

That prints:

```text
1.2345
```

For a local install:

```sh
cargo install --path .
weifmt 1000000000000000000
```

## Flags and arguments

| Name | Kind | Description |
| --- | --- | --- |
| `<wei>` | positional | Unsigned integer amount in wei. Required unless a help or version flag is used. |
| `-h`, `--help` | flag | Print usage and exit with status 0. |
| `-V`, `--version` | flag | Print the crate version and exit with status 0. |

There are no environment variables. The formatter uses 18 decimal places because one ether is 10^18 wei.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Formatting succeeded, or help/version was printed. |
| `1` | The input was empty, contained a non-digit, or overflowed `u128`. |
| `2` | The command line was missing the amount or used an unknown flag. |

## Sample input and output

```text
$ cargo run -- 0
0

$ cargo run -- 1000000000000000000
1

$ cargo run -- 1234500000000000000
1.2345

$ cargo run -- 1
0.000000000000000001
```

Trailing zeroes in the fractional part are removed, but the value itself is unchanged.

## Tests

```sh
cargo test
```

The tests cover zero, whole ether values, fractional values, trailing zeroes, invalid digits, and overflow. Run `cargo fmt --check` and `cargo clippy` if you have those tools available.
