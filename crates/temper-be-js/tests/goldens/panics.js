import {
  dateFromIsoString,
  eqFloat64,
  float64ToInt32,
  int64ToInt32,
  panic,
  stringToFloat64,
  stringToInt32,
  stringToInt64,
} from "@temperlang/core";
import { parseJson } from "@temperlang/std/json";
import {
  CodePart,
  CodeRange,
  CodeSet,
  Group,
  RegexNode,
  Repeat,
} from "@temperlang/std/regex";

/**
 * @param {number} n
 * @returns {number | null}
 */
function positive(n) {
  if (n > 0) {
    return null;
  }
  return n;
}

/**
 * @param {number} n
 * @returns {number}
 */
function explode(n) {
  if (n > 0) {
    panic();
  }
  return n;
}

const zero = positive(0) ?? -1;
const a = positive(1) ?? -1;
const e = stringToInt32("nope", null) ?? -5;
const f = stringToFloat64("x") ?? -6.0;
const digits = /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(48, 57)))]), false))), 1, null, false))).compiled();
/** @type {string | null} */
let t$0;
{
  /** @type {Group | null} */
  let t$1;
  {
    const subject7 = digits.find("none");
    t$1 = subject7 == null ? null : subject7.full;
  }
  const subject6 = t$1;
  t$0 = subject6 == null ? null : subject6.value;
}
const h = t$0 ?? "no digits";
console.log(`${zero} ${a} ${e} ${eqFloat64(f, -6.0)} ${h}`);
const k = stringToInt64("zz", null) ?? -7n;
const l = stringToInt32("99999999999", null) ?? -8;
const m = float64ToInt32(1e20) ?? -9;
const n = int64ToInt32(5000000000n) ?? -10;
/** @type {string | null} */
let t$2;
{
  const subject13 = dateFromIsoString("2023-13-01");
  t$2 = subject13 == null ? null : subject13.toISOString().split("T")[0];
}
const t = t$2 ?? "bad date";
const u = parseJson("[1,") == null ? "bad json" : "parsed";
console.log(`${k.toString()} ${l} ${m} ${n} ${t} ${u}`);
console.log("panicking");
const p = explode(1);
console.log(`after the panic ${p}`);
