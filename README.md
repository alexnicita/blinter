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

## Use the library

```sh
blood pkg add github:alexnicita/blinter@v0.1.0
```

```blood
test "reject placeholders" {
    let hits = blinter.lint("todo!()")
    assert hits[0].rule == "todo"
    assert hits[0].offset == 0
}
```

[`blinter.lint`](src/lint.blood) borrows bytes and returns a `Vec<Finding>` in source order. No dependencies or host permissions. Each finding has a rule ID, zero-based byte offset, one-based line and one-based byte column. `--json` emits one object per line with `path`, `finding` and `message`.

## Blinter and Clippy

Median wall time in milliseconds on an Apple M1 Pro running macOS 26.3, Blood 0.0.24 and Rust 1.101.0.

| Rust input | Bytes | Matching hits | Blinter | Clippy |
| --- | ---: | ---: | ---: | ---: |
| [Camino 1.2.6](https://github.com/camino-rs/camino/blob/86ed28351d83fa7ef8287bcd5af36b8a4f073c0c/src/lib.rs) | 118,642 | 2 | 2.51 | 105.53 |
| One example per rule | 344 | 9 | 2.71 | 28.86 |
| 4,096 generated functions | 616,276 | 0 | 2.83 | 711.21 |
| Same functions plus all nine examples | 616,620 | 9 | 2.83 | 709.35 |

The [benchmark](cli/bench.blood) alternates fresh processes for 11 measured pairs after one warm-up pair. It includes startup, file reads and JSON output, and checks each rule and byte position against a Clippy span. It invokes `clippy-driver` directly with the nine lints enabled. Clippy also type-checks and emits metadata. The timings compare workflows with different scopes.

Reproduce with rustup after building Blinter. Omit the file argument for generated inputs alone.

```sh
rustup toolchain install 1.101.0 --profile minimal --component clippy
curl -fsSL https://raw.githubusercontent.com/camino-rs/camino/86ed28351d83fa7ef8287bcd5af36b8a4f073c0c/src/lib.rs -o camino.rs
RUSTUP_TOOLCHAIN=1.101.0 blood run --release blinter.bench.main -- camino.rs
```

[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT License](LICENSE)
