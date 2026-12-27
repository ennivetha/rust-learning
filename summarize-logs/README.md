# Log Summary

A single-file Rust learning drill focused on core language fundamentals—no external crates or CLI argument parsing.

## What It Covers
- **Variable shadowing & trimming:** Normalizing lines with `let line = line.trim();` and skipping blank/whitespace-only entries.
- **Slices & pattern matching:** Borrowing `&[&str]` views and classifying tags (`INFO`, `WARN`, `ERROR`, `FATAL`, `OTHER`) via `split_once(':')` and `match`.
- **Early exit with labeled loops:** Stopping scan processing on the first `FATAL` entry using `'scan` and `break 'scan`.
- **Local `const` scoping:** Keeping severity tag constants scoped inside `summary_log`.
- **Unit testing:** Inline `#[cfg(test)]` tests covering empty inputs, case insensitivity, malformed lines, and early `FATAL` termination.

## File Layout
- `src/main.rs` — `summary_log`, `main`, and `#[cfg(test)] mod tests`.

## Run & Test
```bash
cargo run
cargo test
cargo clippy