// Times the generated `bytes` benchmarks against hand-written JS doing
// the same work, for temper-be-js's `bytes_benchmarks` test, which puts
// the generated package beside this file. Each round runs every workload
// once each way, alternating which goes first, so background load hits
// both alike; it prints each round's milliseconds, then each workload's
// median per side and their ratio.

import { bytesGetI32Le } from "@temperlang/core";
import {
  base64RoundTrip,
  buildFloats,
  buildRecords,
  appendUtf8s,
  decodeLossy,
  hexRoundTrip,
  lengthOf,
  storeLength,
  sumF64Le,
  sumI32Le,
  sumI64Le,
  sumU32Le,
  utf8RoundTrips,
} from "./bytesbench/index.js";

const ROUNDS = 9;
const SIZE = 1 << 20;
const RECORDS = Math.floor(SIZE / 7);
const F32S = SIZE / 4;

const input = new Uint8Array(SIZE);
for (let i = 0; i < SIZE; i++) {
  input[i] = (i * 31 + 7) & 0xff;
}
const text = "Temper é€\u{1f600} ".repeat(4096);
const encoder = new TextEncoder();
const valid = encoder.encode("Temper é€\u{1f600} ".repeat(61680));
// Every fourth byte 0xFF, which no UTF-8 has, so each is one U+FFFD in
// every decoder.
const invalid = new Uint8Array(SIZE);
for (let i = 0; i < SIZE; i++) {
  if (i % 4 === 3) {
    invalid[i] = 0xff;
  } else {
    invalid[i] = 0x41 + (i % 26);
  }
}

function handSumI32Le(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let sum = 0;
  for (let i = 0; i + 3 < bytes.length; i += 4) {
    sum = (sum + view.getInt32(i, true)) | 0;
  }
  return sum;
}

function helperSumI32Le(bytes) {
  let sum = 0;
  for (let i = 0; i + 3 < bytes.length; i += 4) {
    sum = (sum + bytesGetI32Le(bytes, i)) | 0;
  }
  return sum;
}

function handSumU32Le(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let sum = 0;
  for (let i = 0; i + 3 < bytes.length; i += 4) {
    sum += view.getUint32(i, true);
  }
  return BigInt(sum);
}

// Halves, little endian, so every f64 is finite and the sums agree.
const halves = new Uint8Array(SIZE);
{
  const view = new DataView(halves.buffer);
  for (let i = 0; i + 7 < SIZE; i += 8) {
    view.setFloat64(i, (i / 8) * 0.5, true);
  }
}

function handSumF64Le(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let sum = 0;
  for (let i = 0; i + 7 < bytes.length; i += 8) {
    sum += view.getFloat64(i, true);
  }
  return sum;
}

function handSumI64Le(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let sum = 0n;
  for (let i = 0; i + 7 < bytes.length; i += 8) {
    sum = BigInt.asIntN(64, sum + view.getBigInt64(i, true));
  }
  return sum;
}

function handAppendUtf8s(s, times) {
  let total = 0;
  for (let i = 0; i < times; i++) {
    total += encoder.encode(s).length;
  }
  return total;
}

function handBuildRecords(count) {
  const out = new Uint8Array(count * 7);
  const view = new DataView(out.buffer);
  let at = 0;
  for (let i = 0; i < count; i++) {
    out[at] = i & 0xff;
    view.setUint16(at + 1, i & 0xffff, false);
    view.setInt32(at + 3, i, true);
    at += 7;
  }
  return out;
}

function handBuildF32s(count) {
  const out = new Uint8Array(count * 4);
  const view = new DataView(out.buffer);
  for (let i = 0; i < count; i++) {
    view.setFloat32(i * 4, i * 0.1, true);
  }
  return out;
}

const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
const lossy = new TextDecoder("utf-8", { ignoreBOM: true });

function handUtf8RoundTrips(s, times) {
  let total = 0;
  for (let i = 0; i < times; i++) {
    const back = decoder.decode(encoder.encode(s));
    total += encoder.encode(back).length;
  }
  return total;
}

function buffer(b) {
  return Buffer.from(b.buffer, b.byteOffset, b.byteLength);
}

const workloads = [
  ["typed reads, i32", () => sumI32Le(input), () => handSumI32Le(input)],
  ["typed reads, i32, the runtime's read by hand", () => helperSumI32Le(input), () => handSumI32Le(input)],
  ["typed reads, u32 as bigint", () => sumU32Le(input), () => handSumU32Le(input)],
  ["typed reads, f64", () => sumF64Le(halves), () => handSumF64Le(halves)],
  ["typed reads, i64 as bigint", () => sumI64Le(input), () => handSumI64Le(input)],
  ["utf-8 appends", () => appendUtf8s(text, 64), () => handAppendUtf8s(text, 64)],
  ["an export that only reads 1 MiB", () => lengthOf(input), () => input.length],
  ["an export that stores 1 MiB", () => storeLength(input), () => input.length],
  ["builder appends", () => buildRecords(RECORDS).length, () => handBuildRecords(RECORDS).length],
  ["f32 appends", () => buildFloats(F32S).length, () => handBuildF32s(F32S).length],
  ["utf-8 round trips", () => utf8RoundTrips(text, 64), () => handUtf8RoundTrips(text, 64)],
  ["lossy decode, 1 MiB valid", () => decodeLossy(valid), () => lossy.decode(valid)],
  ["lossy decode, 1 MiB 25% invalid", () => decodeLossy(invalid), () => lossy.decode(invalid)],
  [
    "hex round trip, 1 MiB",
    () => hexRoundTrip(input),
    () => Buffer.from(buffer(input).toString("hex"), "hex").length,
  ],
  [
    "base64 round trip, 1 MiB",
    () => base64RoundTrip(input),
    () => Buffer.from(buffer(input).toString("base64"), "base64").length,
  ],
];

function time(f) {
  const start = performance.now();
  const value = f();
  return [performance.now() - start, value];
}

function median(xs) {
  const sorted = [...xs].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)];
}

for (const [name, temper, hand] of workloads) {
  // Once each to warm up, and to check that both give the same value.
  const [, a] = time(temper);
  const [, b] = time(hand);
  if (a !== b) {
    throw new Error(`${name}: Temper gave ${a}, hand-written ${b}`);
  }
  const temperTimes = [];
  const handTimes = [];
  for (let round = 0; round < ROUNDS; round++) {
    if (round % 2 === 0) {
      temperTimes.push(time(temper)[0]);
      handTimes.push(time(hand)[0]);
    } else {
      handTimes.push(time(hand)[0]);
      temperTimes.push(time(temper)[0]);
    }
  }
  const t = median(temperTimes);
  const h = median(handTimes);
  console.log(`${name}: temper ms ${temperTimes.map((x) => x.toFixed(2)).join(" ")}`);
  console.log(`${name}: hand ms ${handTimes.map((x) => x.toFixed(2)).join(" ")}`);
  console.log(`${name}: median temper ${t.toFixed(2)} hand ${h.toFixed(2)} ratio ${(t / h).toFixed(2)}`);
}
