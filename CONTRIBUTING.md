# Contributing to Blinter

Use [Blood 0.0.24](https://github.com/anomalyco/blood/releases/tag/v0.0.24). A checkout has no packages to fetch. Run `blood test` as you work, then run the same checks as CI.

```sh
blood check
blood lint
blood test --release
blood build --release -o blinter
```

## Your first rule

1. Start in [the scanner tests](src/lint_tests.blood). Show one call that should trigger and a similar expression that should pass. Include a comment or string containing the same spelling.
2. Add the identifier and a useful suggestion to `RULES` in [the library](src/lint.blood). Use Clippy’s name where the checks overlap. Match the whole call name and point at its first byte.
3. Update the README, [Rust reference](bench/rust.rs) and [comparison cases](bench/run.py). Run `python3 bench/run.py` with nightly Rust installed.

Keep checks local to the source file. The library accepts borrowed bytes and has no host permissions. File discovery, parallelism and output belong in [the CLI](cli/main.blood).

For performance work, include the input, platform, commands, medians and finding counts before and after. For a false positive, a tiny Rust snippet is enough to open an issue.

Be kind in reviews and keep feedback specific. Contributions are covered by the [MIT license](LICENSE).
