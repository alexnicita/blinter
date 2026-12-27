# blinter 🩸

A tiny Rust linter written entirely in [Blood](https://github.com/anomalyco/blood). Catch debug prints, placeholders and panic sites before your code compiles.

```console
$ echo 'let value = dbg!(cache.pop().unwrap());' | ./blinter -
<stdin>:1:13: dbg_macro: Remove the debug probe
<stdin>:1:30: unwrap_used: Handle the other case or propagate it with ?
```

## Run it

[Download a binary](https://github.com/alexnicita/blinter/releases/latest) for Apple Silicon or Linux (x86-64 and ARM64). Or build from source with [Blood 0.0.24](https://github.com/anomalyco/blood/releases/tag/v0.0.24).

```sh
git clone https://github.com/alexnicita/blinter
cd blinter
blood build --release -o blinter
./blinter --list
```

```sh
./blinter path/to/crate
./blinter --only dbg_macro,todo src/main.rs
./blinter --json src tests
```

With no arguments Blinter walks the current directory. It scans `.rs` files, skipping symlinks, hidden directories and `target`. Explicit files can have any extension. Use `-` for stdin. Exit codes are **0** for clean, **1** for findings and **2** for errors.

## What it checks

| Rule | Calls |
| --- | --- |
| `dbg_macro` | `dbg!` |
| `print_stdout` · `print_stderr` | `print!`, `println!` · `eprint!`, `eprintln!` |
| `todo` · `unimplemented` | `todo!` · `unimplemented!` |
| `panic` · `unreachable` | `panic!` · `unreachable!` |
| `unwrap_used` · `expect_used` | `.unwrap()`, `.unwrap_err()` · `.expect(…)`, `.expect_err(…)` |

Blood’s SIMD operations scan 64 bytes at a time. Blinter skips strings and nested comments, calculates positions only for hits and preserves output order across parallel workers.

Checks use names as written. A custom `.unwrap()` can trigger, an alias can slip through, and code behind `#[cfg]` stays visible. Blinter ignores lint attributes. Keep [Clippy](https://doc.rust-lang.org/clippy/) for type-aware checks and macro expansion.

## Allow one call

Put a comment immediately before the name, on the same line. The rule must match. A second call on that line is still checked.

```rust
/* blinter:allow print_stdout */ println!("done");
let n = checked./* blinter:allow unwrap_used */ unwrap();
```

## Check staged Rust files

Install `blinter` on your PATH, add this entry under `repos` in `.pre-commit-config.yaml` and run `pre-commit install`.

```yaml
- repo: https://github.com/alexnicita/blinter
  rev: v0.2.0
  hooks:
    - id: blinter
```

In Vim or Neovim, run `:cexpr system('blinter .')` and `:copen` to jump between findings.

## Use the library

```sh
blood pkg add github:alexnicita/blinter@v0.2.0
```

```blood
test "reject placeholders" {
    let hits = blinter.lint("todo!()")
    assert hits[0].rule == "todo"
    assert hits[0].offset == 0
}
```

[`blinter.lint`](src/lint.blood) borrows bytes and returns a `Vec<Finding>` in source order. No dependencies or host permissions. Each finding has a rule ID, zero-based byte offset, one-based line and one-based byte column. `--json` emits one object per line with `path`, `finding` and `message`.

## Blood vs optimized Rust

Median microseconds per in-memory scan on an Apple M1 Pro, macOS 26.3. Both scanners use 64-byte SIMD, the same nine rules and the same exception syntax.

| Input | Bytes | Hits | Blood | Rust |
| --- | ---: | ---: | ---: | ---: |
| [Camino 1.2.6](https://github.com/camino-rs/camino/blob/86ed28351d83fa7ef8287bcd5af36b8a4f073c0c/src/lib.rs) | 118,642 | 2 | 33.99 | 51.71 |
| Nested comments and raw strings | 671,744 | 0 | 253.26 | 320.44 |
| Same with occasional calls | 672,648 | 72 | 263.81 | 435.64 |
| Dense calls | 115,712 | 9,216 | 177.93 | 193.08 |

[Run the comparison](bench/run.py) with Python 3, Blood 0.0.24 and rustup. Pass any additional Rust files as arguments.

```sh
rustup toolchain install nightly-2025-07-24 --profile minimal
curl -fsSL https://raw.githubusercontent.com/camino-rs/camino/86ed28351d83fa7ef8287bcd5af36b8a4f073c0c/src/lib.rs -o /tmp/camino.rs
RUST_TOOLCHAIN=nightly-2025-07-24 python3 bench/run.py /tmp/camino.rs
```

The harness alternates order for 11 measured pairs after one warm-up pair. Each process scans about 16 MB in batches for the inputs above. Timing includes building and dropping findings. Startup, file reads and printing are excluded. Every pair must agree on counts, ordered IDs, offsets, lines and byte columns.

[Blood](cli/bench.blood) uses release mode, optimization level 3 and full LTO. The [Rust reference](bench/rust.rs) uses nightly portable SIMD, `-O`, native CPU tuning, LTO and panic abort. These results compare two implementations on one machine. They don't establish a general language ranking.

[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT License](LICENSE)
