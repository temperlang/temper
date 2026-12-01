import {
  dateFromIsoString,
  dateFromYmd,
  dateToday,
  dateYearsBetween,
  listedGet,
  panic,
} from "@temperlang/core";

/**
 * @param {number} year
 * @param {number} month
 * @param {number} day
 * @returns {globalThis.Date}
 */
function date(year, month, day) {
  {
    const subject = dateFromYmd(year, month, day);
    if (subject == null) {
      panic();
    } else {
      return subject;
    }
  }
}

/**
 * @param {number} year
 * @param {number} month
 * @param {number} day
 * @returns {string}
 */
function check(year, month, day) {
  {
    /** @type {string | null} */
    let t$0;
    {
      const subject2 = dateFromYmd(year, month, day);
      t$0 = subject2 == null ? null : subject2.toISOString().split("T")[0];
    }
    const subject = t$0;
    if (subject == null) {
      return "none";
    } else {
      return subject;
    }
  }
}

const d = date(2023, 6, 29);
console.log(`year    = ${d.getUTCFullYear()}\nmonth   = ${d.getUTCMonth() + 1}\nday     = ${d.getUTCDate()}\nweekday = ${d.getUTCDay() || 7}`);
console.log(`ISO 8601: ${d.toISOString().split("T")[0]}`);
const yonksAgo = date(12, 11, 10);
console.log(`ISO 8601 yonks: ${yonksAgo.toISOString().split("T")[0]}`);
console.log(`yonksAgo.year = ${yonksAgo.getUTCFullYear()}`);
{
  /** @type {readonly number[]} */
  const list = Object.freeze([1700, 1800, 1900, 2000, 2100, 2400]);
  const length = list.length;
  let i = 0;
  while (i < length) {
    const y = listedGet(/** @type {number[]} */ (list), i);
    i = (i + 1) | 0;
    console.log(`${y}: Jan 1 weekday ${date(y, 1, 1).getUTCDay() || 7}, Mar 1 weekday ${date(y, 3, 1).getUTCDay() || 7}`);
  }
}
console.log(`${check(2024, 2, 29)} ${check(2023, 2, 29)} ${check(1900, 2, 29)} ${check(2023, 4, 31)} ${check(2023, 13, 1)} ${check(2023, 0, 1)} ${check(2023, 1, 0)} ${check(2023, 12, 31)}`);
dateToday();
const start = date(2010, 3, 21);
const firstYears = dateYearsBetween(start, date(2012, 3, 20));
console.log(`First years between: ${firstYears}`);
const secondYears = dateYearsBetween(start, date(2012, 3, 21));
console.log(`Second years between: ${secondYears}`);
const rdc = dateFromIsoString("1596-03-31") ?? panic();
console.log(`Happy birthday, René: day=${rdc.getUTCDate()}, month=${rdc.getUTCMonth() + 1}, year=${rdc.getUTCFullYear()}`);
