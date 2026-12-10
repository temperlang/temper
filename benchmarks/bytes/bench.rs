//! Times the generated `bytes` benchmarks against hand-written Rust doing
//! the same work, for temper-be-rust's `bytes_benchmarks` test, as
//! bench.mjs does for JavaScript: a warm-up run of each side that checks
//! both give the same value, then 9 rounds, alternating which side goes
//! first, and each side's median. Each side gives its value as text, so
//! one check fits every workload.

use std::sync::Arc;
use std::time::Instant;

const ROUNDS: usize = 9;
const SIZE: usize = 1 << 20;
const RECORDS: i32 = (SIZE / 7) as i32;
const F32S: i32 = (SIZE / 4) as i32;

type Work<'a> = Box<dyn Fn() -> String + 'a>;

fn hand_sum_i32_le(b: &[u8]) -> i32 {
    (b.chunks_exact(4))
        .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .fold(0i32, i32::wrapping_add)
}

fn hand_sum_u32_le(b: &[u8]) -> i64 {
    (b.chunks_exact(4))
        .map(|c| i64::from(u32::from_le_bytes([c[0], c[1], c[2], c[3]])))
        .sum()
}

fn hand_build_records(count: i32) -> Vec<u8> {
    let mut out = Vec::new();
    for i in 0..count {
        out.push(i as u8);
        out.extend_from_slice(&(i as u16).to_be_bytes());
        out.extend_from_slice(&i.to_le_bytes());
    }
    out
}

fn hand_build_f32s(count: i32) -> Vec<u8> {
    let mut out = Vec::new();
    for i in 0..count {
        out.extend_from_slice(&((f64::from(i) * 0.1) as f32).to_le_bytes());
    }
    out
}

fn hand_set_u16s(b: &[u8]) -> Vec<u8> {
    let mut out = b.to_vec();
    for i in (0..b.len().saturating_sub(1)).step_by(2) {
        let v = u16::from_le_bytes([b[i], b[i + 1]]);
        out[i..i + 2].copy_from_slice(&v.to_be_bytes());
    }
    out
}

fn hand_concat_slices(b: &[u8], size: usize) -> usize {
    let pieces: Vec<&[u8]> = b.chunks(size).collect();
    pieces.concat().len()
}

fn hand_utf8_round_trips(text: &str, times: i32) -> i32 {
    let mut total = 0;
    for _ in 0..times {
        let back = std::str::from_utf8(text.as_bytes()).unwrap().to_string();
        total += back.len() as i32;
    }
    total
}

fn hand_hex_round_trip(b: &[u8]) -> usize {
    let digits = b"0123456789abcdef";
    let mut hex = String::with_capacity(b.len() * 2);
    for &c in b {
        hex.push(char::from(digits[usize::from(c >> 4)]));
        hex.push(char::from(digits[usize::from(c & 15)]));
    }
    let back: Vec<u8> = (hex.as_bytes().chunks_exact(2))
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    back.len()
}

fn hand_base64_round_trip(b: &[u8]) -> usize {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(b.len().div_ceil(3) * 4);
    for chunk in b.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        let sextets = [n >> 18, (n >> 12) & 63, (n >> 6) & 63, n & 63];
        for (i, &s) in sextets.iter().enumerate() {
            match i <= chunk.len() {
                true => text.push(char::from(alphabet[s as usize])),
                false => text.push('='),
            }
        }
    }
    let mut values = [255u8; 256];
    for (v, &c) in alphabet.iter().enumerate() {
        values[usize::from(c)] = v as u8;
    }
    let mut back = Vec::with_capacity(text.len() / 4 * 3);
    let (mut n, mut bits) = (0u32, 0);
    for &c in text.as_bytes().iter().take_while(|&&c| c != b'=') {
        let v = values[usize::from(c)];
        assert!(v != 255, "not base64");
        n = (n << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            back.push((n >> bits) as u8);
        }
    }
    back.len()
}

fn ms(f: &Work) -> f64 {
    let start = Instant::now();
    f();
    start.elapsed().as_secs_f64() * 1000.0
}

fn median(xs: &[f64]) -> f64 {
    let mut sorted = xs.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted[sorted.len() / 2]
}

fn shown(xs: &[f64]) -> String {
    let parts: Vec<String> = xs.iter().map(|x| format!("{x:.2}")).collect();
    parts.join(" ")
}

/// Every fourth byte 0xFF, which no UTF-8 has, so each is one U+FFFD in
/// every decoder.
fn invalid_byte(i: usize) -> u8 {
    match i % 4 {
        3 => 0xFF,
        _ => 0x41 + (i % 26) as u8,
    }
}

fn main() {
    let raw: Vec<u8> = (0..SIZE).map(|i| (i * 31 + 7) as u8).collect();
    let input: Arc<[u8]> = raw.into();
    let text = Arc::new("Temper é€\u{1f600} ".repeat(4096));
    let valid: Arc<[u8]> = "Temper é€\u{1f600} ".repeat(61680).into_bytes().into();
    let invalid: Arc<[u8]> = (0..SIZE).map(invalid_byte).collect::<Vec<u8>>().into();
    let workloads: Vec<(&str, Work, Work)> = vec![
        (
            "typed reads, i32",
            Box::new(|| bytesbench::sum_i32_le(input.clone()).to_string()),
            Box::new(|| hand_sum_i32_le(&input).to_string()),
        ),
        (
            "typed reads, u32",
            Box::new(|| bytesbench::sum_u32_le(input.clone()).to_string()),
            Box::new(|| hand_sum_u32_le(&input).to_string()),
        ),
        (
            "an export that only reads 1 MiB",
            Box::new(|| bytesbench::length_of(input.clone()).to_string()),
            Box::new(|| input.len().to_string()),
        ),
        (
            "an export that stores 1 MiB",
            Box::new(|| bytesbench::store_length(input.clone()).to_string()),
            Box::new(|| input.len().to_string()),
        ),
        (
            "builder appends",
            Box::new(|| bytesbench::build_records(RECORDS).len().to_string()),
            Box::new(|| hand_build_records(RECORDS).len().to_string()),
        ),
        (
            "f32 appends",
            Box::new(|| bytesbench::build_floats(F32S).len().to_string()),
            Box::new(|| hand_build_f32s(F32S).len().to_string()),
        ),
        (
            "builder sets",
            Box::new(|| format!("{:?}", &bytesbench::set_u16_s(input.clone())[..8])),
            Box::new(|| format!("{:?}", &hand_set_u16s(&input)[..8])),
        ),
        (
            "concat of 64-byte slices, 1 MiB",
            Box::new(|| bytesbench::concat_slices(input.clone(), 64).to_string()),
            Box::new(|| hand_concat_slices(&input, 64).to_string()),
        ),
        (
            "utf-8 round trips",
            Box::new(|| bytesbench::utf8_round_trips(text.clone(), 64).to_string()),
            Box::new(|| hand_utf8_round_trips(&text, 64).to_string()),
        ),
        (
            "lossy decode, 1 MiB valid",
            Box::new(|| bytesbench::decode_lossy(valid.clone()).to_string()),
            Box::new(|| String::from_utf8_lossy(&valid).into_owned()),
        ),
        (
            "lossy decode, 1 MiB 25% invalid",
            Box::new(|| bytesbench::decode_lossy(invalid.clone()).to_string()),
            Box::new(|| String::from_utf8_lossy(&invalid).into_owned()),
        ),
        (
            "hex round trip, 1 MiB",
            Box::new(|| bytesbench::hex_round_trip(input.clone()).to_string()),
            Box::new(|| hand_hex_round_trip(&input).to_string()),
        ),
        (
            "base64 round trip, 1 MiB",
            Box::new(|| bytesbench::base64_round_trip(input.clone()).to_string()),
            Box::new(|| hand_base64_round_trip(&input).to_string()),
        ),
    ];
    for (name, temper, hand) in &workloads {
        assert_eq!(temper(), hand(), "{name}: Temper and hand-written values differ");
        let mut temper_times = Vec::new();
        let mut hand_times = Vec::new();
        for round in 0..ROUNDS {
            match round % 2 {
                0 => {
                    temper_times.push(ms(temper));
                    hand_times.push(ms(hand));
                }
                _ => {
                    hand_times.push(ms(hand));
                    temper_times.push(ms(temper));
                }
            }
        }
        let (t, h) = (median(&temper_times), median(&hand_times));
        println!("{name}: temper ms {}", shown(&temper_times));
        println!("{name}: hand ms {}", shown(&hand_times));
        println!("{name}: median temper {t:.2} hand {h:.2} ratio {:.2}", t / h);
    }
}
