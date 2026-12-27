#![feature(portable_simd)]
use std::{
    hint::black_box,
    io::{self, Read, Write},
    simd::{cmp::SimdPartialEq, u8x64},
    time::Instant,
};

type Hit = (&'static str, usize, usize, usize);

fn space(s: &[u8]) -> usize {
    match s {
        [9..=13 | 32, ..] => 1,
        [194, 133, ..] => 2,
        [226, 128, 142 | 143 | 168 | 169, ..] => 3,
        _ => 0,
    }
}
fn newline(s: &[u8]) -> usize {
    let mut chunks = s.chunks_exact(64);
    for (i, chunk) in chunks.by_ref().enumerate() {
        let mask = u8x64::from_slice(chunk)
            .simd_eq(u8x64::splat(b'\n'))
            .to_bitmask();
        if mask != 0 {
            return i * 64 + mask.trailing_zeros() as usize;
        }
    }
    let tail = chunks.remainder();
    s.len() - tail.len() + tail.iter().position(|&c| c == 10).unwrap_or(tail.len())
}

fn skip(s: &[u8], mut i: usize) -> usize {
    loop {
        let n = space(&s[i..]);
        if n != 0 {
            i += n;
            continue;
        }
        if s[i..].starts_with(b"//") {
            i += newline(&s[i..]);
        } else if s[i..].starts_with(b"/*") {
            i += 2;
            let mut depth = 1;
            while depth > 0 {
                match s.get(i..i + 2) {
                    Some(b"/*") => {
                        depth += 1;
                        i += 2
                    }
                    Some(b"*/") => {
                        depth -= 1;
                        i += 2
                    }
                    None => return s.len(),
                    _ => i += 1,
                }
            }
        } else {
            return i;
        }
    }
}
fn quoted(s: &[u8], q: usize) -> usize {
    if s.get(q + 1) == Some(&39) && (s[..q].ends_with(b"'") || s[..q].ends_with(b"'\\")) {
        return q + 2;
    }
    let mut p = q;
    while p > 0 && s[p - 1] == b'#' {
        p -= 1
    }
    let raw = s[..p].ends_with(b"r");
    let mut i = q + 1;
    while i < s.len() {
        if s[i] == 34 {
            if !raw {
                return i + 1;
            }
            if s[i + 1..].starts_with(&s[p..q]) {
                return i + 1 + q - p;
            }
        }
        i += if !raw && s[i] == 92 { 2 } else { 1 };
    }
    s.len()
}
fn call(s: &[u8], i: usize, j: usize) -> Option<(usize, &'static str)> {
    if s[i] == b'.' {
        if s[..i].ends_with(b".") {
            return None;
        }
        if !matches!(*s.get(i+1)?, b'u'|b'e'|b'r'|b'/'|0..=32|128..=255) {
            return None;
        }
        let mut a = skip(s, i + 1);
        if s[a..].starts_with(b"r#") {
            a += 2
        }
        let id = match s.get(a..a + 6)? {
            b"unwrap" => "unwrap_used",
            b"expect" => "expect_used",
            _ => return None,
        };
        let b = a
            + 6
            + if s[a + 6..].starts_with(b"_err") {
                4
            } else {
                0
            };
        return (s.get(skip(s, b)) == Some(&b'(')).then_some((a, id));
    }
    let mut b = i;
    while b > 0 {
        let mut k = b - 1;
        while k > 0 && s[k] & 192 == 128 {
            k -= 1
        }
        if space(&s[k..]) == 0 {
            break;
        }
        b = k;
    }
    let mut a = b;
    while a > 0 && (s[a - 1].is_ascii_alphanumeric() || s[a - 1] == 95) {
        a -= 1
    }
    if a > 0 && s[a - 1] >= 128 && &s[..a] != b"\xef\xbb\xbf" {
        let mut k = a - 1;
        while k > 0 && s[k] & 192 == 128 {
            k -= 1
        }
        if space(&s[k..]) == 0 {
            return None;
        }
    }
    let id = match &s[a..b] {
        b"dbg" => "dbg_macro",
        b"todo" => "todo",
        b"panic" => "panic",
        b"unreachable" => "unreachable",
        b"unimplemented" => "unimplemented",
        b"print" | b"println" => "print_stdout",
        b"eprint" | b"eprintln" => "print_stderr",
        _ => return None,
    };
    matches!(s.get(skip(s, j + 1)), Some(b'(' | b'[' | b'{')).then_some((a, id))
}
fn lint(s: &[u8]) -> Vec<Hit> {
    let mut out = Vec::new();
    let mut resume = if s.starts_with(b"\xef\xbb\xbf") { 3 } else { 0 };
    if s[resume..].starts_with(b"#!") && s.get(skip(s, resume + 2)) != Some(&91) {
        resume = s.iter().position(|&c| c == 10).unwrap_or(s.len())
    }
    let (mut last, mut line, mut col) = (0, 1, 1);
    let mut base = 0;
    while base < s.len() {
        let v = if s.len() - base >= 64 {
            u8x64::from_slice(&s[base..])
        } else {
            u8x64::load_or_default(&s[base..])
        };
        let mut bits = (v.simd_eq(u8x64::splat(46))
            | v.simd_eq(u8x64::splat(33))
            | v.simd_eq(u8x64::splat(47))
            | v.simd_eq(u8x64::splat(34)))
        .to_bitmask();
        while bits != 0 {
            let i = base + bits.trailing_zeros() as usize;
            bits &= bits - 1;
            if i < resume {
                continue;
            }
            let mut j = i;
            match s[i] {
                34 => {
                    resume = quoted(s, i);
                    continue;
                }
                47 => {
                    j = skip(s, i);
                    resume = j;
                    if s.get(j) != Some(&33) {
                        continue;
                    }
                    resume += 1
                }
                _ => (),
            }
            let Some((a, id)) = call(s, i, j) else {
                continue;
            };
            let mut end = a;
            if s[..end].ends_with(b"r#") {
                end -= 2
            }
            while matches!(s[..end].last(), Some(32 | 9)) {
                end -= 1
            }
            if s[..end].ends_with(b"*/")
                && s[..end].ends_with(format!("/* blinter:allow {id} */").as_bytes())
            {
                continue;
            }
            let gap = &s[last..a];
            if let Some(k) = gap.iter().rposition(|&c| c == 10) {
                line += gap.iter().filter(|&&c| c == 10).count();
                col = gap.len() - k;
            } else {
                col += gap.len()
            }
            last = a;
            out.push((id, a, line, col));
        }
        base = (base + 64).max(resume);
    }
    out
}
fn main() -> io::Result<()> {
    let mut s = Vec::new();
    io::stdin().read_to_end(&mut s)?;
    let rounds = 16000000 / s.len().max(1024) + 1;
    let start = Instant::now();
    let total: usize = (0..rounds)
        .map(|_| black_box(lint(black_box(&s))).len())
        .sum();
    let ns = start.elapsed().as_nanos() / rounds as u128;
    let mut out = io::stdout().lock();
    writeln!(out, "{}\n{total}", ns)?;
    for (id, a, line, col) in lint(&s) {
        writeln!(out, "{id} {a} {line} {col}")?;
    }
    Ok(())
}
