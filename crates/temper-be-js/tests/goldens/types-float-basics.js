import {
  clampInt64,
  cmpFloat64,
  eqFloat64,
  float64ToInt32,
  float64ToInt32Unsafe,
  float64ToInt64,
  float64ToInt64Unsafe,
  float64ToString,
  int64ToFloat64,
  int64ToFloat64Unsafe,
  stringToFloat64,
} from "@temperlang/core";

/**
 * @param {number} a
 * @param {number} b
 * @returns {boolean}
 */
function gt(a, b) {
  return cmpFloat64(a, b) > 0;
}

/**
 * @param {number} a
 * @param {number} b
 * @returns {boolean}
 */
function lt(a, b) {
  return cmpFloat64(a, b) < 0;
}

/**
 * @param {number} a
 * @param {number} b
 * @returns {boolean}
 */
function eq(a, b) {
  return eqFloat64(a, b);
}

/**
 * @param {number} a
 * @param {number} b
 * @returns {boolean}
 */
function neq(a, b) {
  return !eqFloat64(a, b);
}

/**
 * @param {number} a
 * @param {number} b
 * @returns {number}
 */
function add(a, b) {
  return a + b;
}

/** @param {string} string */
function checkParse(string) {
  /** @type {string | null} */
  let t$0;
  {
    const subject2 = stringToFloat64(string);
    t$0 = subject2 == null ? null : float64ToString(subject2);
  }
  const converted = t$0 ?? "failed";
  console.log(`Parse ${string} -> ${converted}`);
}

/** @param {string} string */
function checkTiny(string) {
  const parsed = stringToFloat64(string);
  const positive = parsed == null ? "failed" : (cmpFloat64(parsed, 0.0) > 0).toString();
  console.log(`Parse ${string} > 0 -> ${positive}`);
}

const negativeZero = -0.0;
let zero = 0.0;
zero = zero;
let one = 1.0;
one = one;
let two = 2.0;
two = two;
let three = 3.0;
three = three;
if (gt(one, zero)) {
  console.log("greater than");
}
if (lt(zero, one)) {
  console.log("less than");
}
if (eq(zero, one)) {
  console.log("equality is wrong");
}
if (neq(zero, one)) {
  console.log("inequality");
}
console.log(float64ToString(zero));
if (neq(negativeZero, zero)) {
  console.log("zeroes not equal");
}
if (lt(negativeZero, zero)) {
  console.log("negZero < zero");
}
if (eqFloat64(zero - zero, zero)) {
  console.log("zero subtraction");
}
if (eqFloat64(zero + zero, zero)) {
  console.log("zero addition");
}
if (eqFloat64(negativeZero - zero, negativeZero)) {
  console.log("negative zero minus zero is negative");
}
if (eqFloat64(negativeZero + zero, zero)) {
  console.log("negative zero plus zero is positive");
}
if (eqFloat64(zero - negativeZero, zero)) {
  console.log("zero minus negative zero is zero");
}
if (eqFloat64(zero + negativeZero, zero)) {
  console.log("zero plus negative zero is zero");
}
if (eqFloat64(negativeZero - negativeZero, zero)) {
  console.log("negative zero minus negative zero is zero");
}
if (eqFloat64(negativeZero + negativeZero, negativeZero)) {
  console.log("negative zero plus negative zero is negative zero");
}
console.log(float64ToString(negativeZero));
let third = one / three;
third = third;
let half = one / two;
half = half;
let twoThirds = two / three;
twoThirds = twoThirds;
if (gt(third, half)) {
  console.log("oops third > half");
}
if (gt(half, twoThirds)) {
  console.log("oops half > twoThirds");
}
if (neq(third * two, twoThirds)) {
  console.log("misaligned multiplication");
}
if (neq(add(third, twoThirds), one)) {
  console.log("doesn't add back up");
}
console.log(float64ToString(half));
console.log(float64ToString(4.0 ** -half));
console.log(float64ToString(third));
console.log(float64ToString(twoThirds));
console.log(float64ToString(one));
const almostBig = 1e25 * one;
console.log(float64ToString(almostBig));
let big = 99999999999999.0 * 999999999999.0;
big = big;
console.log(float64ToString(big));
let bigger = big * big * big * big * big * big * big * big;
bigger = bigger;
console.log(float64ToString(bigger));
const middling = -1500.0 * one;
console.log(`${float64ToString(middling)} ${float64ToString(1000000.0 * one)} ${float64ToString(9999999.0 * one)} ${float64ToString(0.001 * one)}`);
console.log(`${float64ToString(1e21 * one)} ${float64ToString(1.5e-10 * one)} ${float64ToString(2e23 * one)}`);
let biggest = bigger * bigger * bigger * bigger * bigger * bigger;
biggest = biggest;
console.log(`biggest ${float64ToString(biggest)}`);
let tiniest = one / biggest;
tiniest = tiniest;
console.log(`tiniest ${float64ToString(tiniest)}`);
let negativeInfinity = biggest * -1.0;
negativeInfinity = negativeInfinity;
console.log(`negative infinity ${float64ToString(negativeInfinity)}`);
let infinity = Infinity;
infinity = infinity;
console.log(float64ToString(infinity));
console.log("processed an infinity");
let nan = NaN;
nan = nan;
console.log(float64ToString(nan));
if (cmpFloat64(nan, infinity) > 0) {
  console.log("NaN is biggest");
} else {
  console.log("Infinity is biggest");
}
console.log(`NaN == NaN? ${eqFloat64(nan, NaN)}`);
console.log(`Int to float: ${float64ToString(float64ToInt32Unsafe(two))}`);
console.log(`Positive to int: ${float64ToInt32Unsafe(4.9 * one)}`);
console.log(`Negative to int: ${float64ToInt32Unsafe(-4.9 * one)}`);
/** @type {string | null} */
let t$1;
{
  const subject2 = float64ToInt32(infinity);
  t$1 = subject2 == null ? null : subject2.toString();
}
console.log(`Infinity to int: ${t$1 ?? "no"}`);
/** @type {string | null} */
let t$2;
{
  const subject4 = float64ToInt32(NaN);
  t$2 = subject4 == null ? null : subject4.toString();
}
console.log(`NaN to int: ${t$2 ?? "no"}`);
const oneInt64 = float64ToInt64Unsafe(one);
const notSoBig = clampInt64(2147483647n * oneInt64);
const notSoSmall = clampInt64(-2147483648n * oneInt64);
const slightlyBigger = float64ToInt64Unsafe(int64ToFloat64Unsafe(notSoBig) + 1.5);
const slightlySmaller = float64ToInt64Unsafe(int64ToFloat64Unsafe(notSoSmall) - 1.5);
const tooBigForFloat64 = clampInt64(9007199254740992n * (float64ToInt64(one) ?? 0n));
const okToConvert64 = int64ToFloat64Unsafe(clampInt64(tooBigForFloat64 - 1n));
const sneakyBig = okToConvert64 + 1.0;
console.log(`Bigger to Int64: ${slightlyBigger.toString()}`);
console.log(`Smaller to Int64: ${slightlySmaller.toString()}`);
console.log(`Barely ok to Int64: ${float64ToInt64Unsafe(okToConvert64).toString()}`);
/** @type {string | null} */
let t$3;
{
  const subject7 = float64ToInt64(sneakyBig);
  t$3 = subject7 == null ? null : subject7.toString();
}
console.log(`Sneaky big to Int64: ${t$3 ?? "no"}`);
/** @type {string | null} */
let t$4;
{
  const subject9 = int64ToFloat64(tooBigForFloat64);
  t$4 = subject9 == null ? null : float64ToString(subject9);
}
console.log(`Too big Int64 to Float64: ${t$4 ?? "no"}`);
/** @type {string | null} */
let t$5;
{
  const subject11 = float64ToInt64(infinity);
  t$5 = subject11 == null ? null : subject11.toString();
}
console.log(`Infinity to Int64: ${t$5 ?? "no"}`);
/** @type {string | null} */
let t$6;
{
  const subject13 = float64ToInt64(NaN);
  t$6 = subject13 == null ? null : subject13.toString();
}
console.log(`NaN to Int64: ${t$6 ?? "no"}`);
checkParse("-1.5");
checkParse("-0");
checkParse("2.0");
checkParse("2");
checkParse(" 2 ");
checkParse("5e-1");
checkParse("NaN");
checkParse("-Infinity");
checkTiny("2.225e-308");
checkTiny("5e-324");
checkParse("1e-400");
checkParse("-1e-400");
checkParse("2.");
checkParse(".2");
checkParse("2.0.0");
checkParse("-inf");
checkParse("totally");
