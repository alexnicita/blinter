"""Run from the repository root with Blood and nightly Rust on PATH."""
from os import environ
from pathlib import Path
from statistics import median
from subprocess import check_call, check_output
from sys import argv
from tempfile import TemporaryDirectory


def compare(name, source, expected=None):
    times = [[], []]
    reference = None
    for n in range(12):
        for side in (n % 2, 1 - n % 2):
            ns, *rows = check_output([bins[side]], input=source).splitlines()
            if int(rows[0]) != (len(rows) - 1) * (16000000 // max(len(source), 1024) + 1):
                raise SystemExit(f"inconsistent hit count on {name}")
            if reference is None:
                reference = rows
            if rows != reference or (expected is not None and len(rows) != expected + 1):
                raise SystemExit(f"diagnostic mismatch on {name}")
            if n:
                times[side].append(int(ns))
    blood, rust = (median(t) / 1000 for t in times)
    print(f"{name}  {len(source)} bytes  {len(rows)-1} hits  Blood {blood:.2f} µs  Rust {rust:.2f} µs")


with TemporaryDirectory() as tmp:
    bins = [Path(tmp) / name for name in ("blood-scan", "rust-scan")]
    check_call(["blood", "build", "blinter.bench.main", "--release", "--opt", "3",
                "--lto", "full", "-o", bins[0]])
    check_call(["rustc", "+" + environ.get("RUST_TOOLCHAIN", "nightly"), "-O", "-Ctarget-cpu=native", "-Clto",
                "-Cpanic=abort", "bench/rust.rs", "-o", bins[1]])
    clean = b'fn f(s: &str) { /* /* dbg!() */ */ let _ = s.trim().strip_prefix(r#"todo!()"#); }\n'
    hits = b'dbg!(x.unwrap()); todo!(); panic!(); unreachable!(); unimplemented!(); print!(); eprintln!(); x.expect_err("x");\n'
    compare("edges", ('\ufeff#!/bin/sh dbg!()\nβdbg!();\u200eprint /* x */ !(); '
                      '/* blinter:allow todo */ todo!(); v.r#unwrap_err();').encode(), 2)
    compare("clean", clean * 8192, 0)
    compare("sparse", (clean * 1024 + hits) * 8, 72)
    compare("dense", hits * 1024, 9216)
    for path in argv[1:]:
        compare(path, Path(path).read_bytes())
