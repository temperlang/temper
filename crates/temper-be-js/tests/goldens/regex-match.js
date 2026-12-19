import {
  MissingKey,
  listedGet,
  listedJoin,
  mappedForEach,
  mappedGet,
  panic,
  stringCountBetween,
  stringNext,
} from "@temperlang/core";
import {
  Begin,
  Capture,
  CodePart,
  CodePoints,
  CodeRange,
  CodeSet,
  Digit,
  Dot,
  End,
  Group,
  Match,
  Or,
  Regex,
  RegexCaptureError,
  RegexError,
  RegexNode,
  Repeat,
  Sequence,
  Space,
  Word,
  WordBoundary,
  entire,
  oneOrMore,
  optional,
} from "@temperlang/std/regex";

/** @param {Group} group */
function checkGroup(group) {
  const name = group.name;
  const value = group.value;
  const begin = group.begin;
  const end = group.end;
  const size = stringCountBetween(text, begin, end).toString();
  const begin2 = stringCountBetween(text, 0, begin).toString();
  console.log(`match group '${name}': '${value}' at ${begin2} size ${size}`);
}

/**
 * @param {number} index
 * @returns {string}
 */
function at(index) {
  return stringCountBetween(abc, 0, index).toString();
}

/**
 * @param {Regex} regex
 * @param {string} text
 */
function showSplit(regex, text) {
  /** @type {readonly string[]} */
  const parts = regex.split(text);
  console.log(`split ${text}: ${parts.length} [${listedJoin(/** @type {string[]} */ (parts), "|", (it) => it)}]`);
}

/**
 * @param {Regex} regex
 * @param {string} text
 */
function showCaptures(regex, text) {
  const m = regex.find(text) ?? panic();
  let line = `[${m.full.value}]`;
  /**
   * @param {string} name
   * @param {Group} group
   */
  function fn(name, group) {
    const at = stringCountBetween(text, 0, group.begin);
    line = `${line} ${name}=${group.value}@${at}`;
  }
  mappedForEach(m.groups, fn);
  console.log(line);
}

/** @type {Regex} */
let regex;
try {
  regex = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (oneOrMore(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints("ab")))]))))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("c")))])))).compiled();
} catch (failure) {
  if (!(failure instanceof RegexError)) throw failure;
  regex = panic("panic", failure);
}
/** @type {Regex} */
let full;
try {
  full = entire(regex.data).compiled();
} catch (failure2) {
  if (!(failure2 instanceof RegexError)) throw failure2;
  full = panic("panic", failure2);
}
/** @type {readonly string[]} */
const strings = Object.freeze(["abc", "ac", "bbabac", "ab", "dc", "acc", "cbc"]);
{
  const length = strings.length;
  let i = 0;
  while (i < length) {
    const string = listedGet(/** @type {string[]} */ (strings), i);
    i = (i + 1) | 0;
    console.log(`found ${string}: ${regex.found(string)}`);
    console.log(`matches ${string}: ${full.found(string)}`);
  }
}
const catcher = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), 1, null, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("intro", /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("b"))), 1, null, false)))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("c"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("option1", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("d")))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("alphaOption2", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("e"))))))]))))])))));
const text = "🌍aaabbceef";
const match = catcher.find(text) ?? panic();
checkGroup(match.full);
checkGroup(mappedGet(match.groups, "intro"));
checkGroup(mappedGet(match.groups, "alphaOption2"));
const thing = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(97, 122)))]), false))), 1, null, false))));
const multiText = "---abc---xyz---";
const first = thing.find(multiText) ?? panic();
const second = thing.find(multiText, first.full.end) ?? panic();
console.log(`Found both ${first.full.value} and ${second.full.value}.`);
const moreText = "🌍aaabbcee🌎abcd🌏";

/**
 * @param {Match} match
 * @returns {string}
 */
function fn(match) {
  /** @type {Map<string, Group>} */
  const groups = match.groups;
  /** @type {string} */
  let option1;
  try {
    option1 = mappedGet(groups, "option1").value;
  } catch (e$) {
    if (!(e$ instanceof MissingKey)) throw e$;
    option1 = "";
  }
  /** @type {string} */
  let alphaOption2;
  try {
    alphaOption2 = mappedGet(groups, "alphaOption2").value;
  } catch (e$) {
    if (!(e$ instanceof MissingKey)) throw e$;
    alphaOption2 = "";
  }
  const begin = stringCountBetween(moreText, 0, match.full.begin);
  return `-${option1}${alphaOption2}${begin}-`;
}

const replaced = catcher.replace(moreText, fn);
console.log(`replaced: ${replaced}`);
const notReplaced = catcher.replace("nope", (match) => "hi");
console.log(`not replaced: ${notReplaced}`);
/** @type {string | null} */
let t$0;
{
  /** @type {Group | null} */
  let t$1;
  {
    const subject6 = catcher.find("not here");
    t$1 = subject6 == null ? null : subject6.full;
  }
  const subject5 = t$1;
  t$0 = subject5 == null ? null : subject5.value;
}
const noMatch = t$0 ?? "sorry";
console.log(`No match says ${noMatch}`);
const or = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("ab"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("bc")))]))))).data;
const option1 = "ab";
const option2 = "bc";
const optionNone = "cb";
/** @type {boolean} */
let t$2;
try {
  t$2 = or.found(option1);
} catch (failure3) {
  if (!(failure3 instanceof RegexError)) throw failure3;
  t$2 = panic("panic", failure3);
}
console.log(`or option 1: ${t$2}`);
/** @type {boolean} */
let t$3;
try {
  t$3 = or.found(option2);
} catch (failure4) {
  if (!(failure4 instanceof RegexError)) throw failure4;
  t$3 = panic("panic", failure4);
}
console.log(`or option 2: ${t$3}`);
/** @type {boolean} */
let t$4;
try {
  t$4 = or.found(optionNone);
} catch (failure5) {
  if (!(failure5 instanceof RegexError)) throw failure5;
  t$4 = panic("panic", failure5);
}
console.log(`or option none: ${t$4}`);
const begin = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a")))])))));
const beginsWithATrue = "ab";
const beginsWithAFalse = "bab";
console.log(`begin true: ${begin.found(beginsWithATrue)}`);
console.log(`begin false: ${begin.found(beginsWithAFalse)}`);
/** @type {Regex} */
let negatedBasic;
try {
  negatedBasic = entire(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(97, 99)))]), true)))]))))).data).compiled();
} catch (failure6) {
  if (!(failure6 instanceof RegexError)) throw failure6;
  negatedBasic = panic("panic", failure6);
}
const nbTrue = "a🌍";
const nbFalse = "ac";
console.log(`negated basic true: ${negatedBasic.found(nbTrue)}`);
console.log(`negated basic false: ${negatedBasic.found(nbFalse)}`);
const simplerLines = "It was the best of times.\nIt was the worst of times.";
/** @type {string | null} */
let t$5;
{
  /** @type {Group | null} */
  let t$6;
  {
    const subject9 = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([]), true))), 1, null, false)))).find(simplerLines);
    t$6 = subject9 == null ? null : subject9.full;
  }
  const subject8 = t$6;
  t$5 = subject8 == null ? null : subject8.value;
}
console.log(t$5 ?? "-");
/** @type {string | null} */
let t$7;
{
  /** @type {Group | null} */
  let t$8;
  {
    const subject12 = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([]), false))), 1, null, false)))).find(simplerLines);
    t$8 = subject12 == null ? null : subject12.full;
  }
  const subject11 = t$8;
  t$7 = subject11 == null ? null : subject11.value;
}
console.log(t$7 ?? "-");
const anyCode = new CodeSet(Object.freeze([]), true);
/** @type {Regex} */
let oneCode;
try {
  oneCode = entire(/** @type {RegexNode} */ (/** @type {unknown} */ (anyCode))).compiled();
} catch (failure7) {
  if (!(failure7 instanceof RegexError)) throw failure7;
  oneCode = panic("panic", failure7);
}
/** @type {Regex} */
let twoCodes;
try {
  twoCodes = entire(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (anyCode)), 2, 2)))).compiled();
} catch (failure8) {
  if (!(failure8 instanceof RegexError)) throw failure8;
  twoCodes = panic("panic", failure8);
}
/** @type {Regex} */
let twoBasic;
try {
  twoBasic = entire(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(0, 65535)))])))), 2, 2)))).compiled();
} catch (failure9) {
  if (!(failure9 instanceof RegexError)) throw failure9;
  twoBasic = panic("panic", failure9);
}
console.log(`any: ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([]), true))), /** @type {RegexNode} */ (/** @type {unknown} */ (End))]))))).found("🌍")} ${oneCode.found("🌍")} ${twoCodes.found("🌍")} ${twoCodes.found("a🌍")}`);
console.log(`halves: ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (Dot)), 2, 2, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (End))]))))).found("🌍")} ${twoBasic.found("🌍")} ${twoBasic.found("ab")}`);
/** @type {Regex} */
let notLow;
try {
  notLow = /** @type {RegexNode} */ (/** @type {unknown} */ (oneOrMore(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(0, 47)))]), true)))))).compiled();
} catch (failure10) {
  if (!(failure10 instanceof RegexError)) throw failure10;
  notLow = panic("panic", failure10);
}
/** @type {string | null} */
let t$9;
{
  /** @type {Group | null} */
  let t$10;
  {
    const subject15 = notLow.find("-/a🌍-");
    t$10 = subject15 == null ? null : subject15.full;
  }
  const subject14 = t$10;
  t$9 = subject14 == null ? null : subject14.value;
}
console.log(`not low: ${t$9 ?? "-"}`);
/** @type {string | null} */
let t$11;
{
  /** @type {Group | null} */
  let t$12;
  {
    const subject18 = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints("\t"))), /** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints("\n"))), /** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints(" "))), /** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints(">")))]), true))), 1, null, false)))).find("ab>c");
    t$12 = subject18 == null ? null : subject18.full;
  }
  const subject17 = t$12;
  t$11 = subject17 == null ? null : subject17.value;
}
console.log(`not space or >: ${t$11 ?? "-"}`);
const idStart = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(97, 122))), /** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(65, 90))), /** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints("_")))]), false)))).data;
const idContinue = new Or(Object.freeze([idStart, new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(48, 57)))]), false)))).data]));
/** @type {Regex} */
let word;
try {
  word = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (WordBoundary)), idStart, /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (idContinue)), 0, null))), /** @type {RegexNode} */ (/** @type {unknown} */ (WordBoundary))])))).compiled();
} catch (failure11) {
  if (!(failure11 instanceof RegexError)) throw failure11;
  word = panic("panic", failure11);
}
const expected = "def_456";
/** @type {string | null} */
let t$13;
{
  /** @type {Group | null} */
  let t$14;
  {
    const subject21 = word.find(`123_abc ${expected} ghi_789`);
    t$14 = subject21 == null ? null : subject21.full;
  }
  const subject20 = t$14;
  t$13 = subject20 == null ? null : subject20.value;
}
const found = t$13 ?? "-";
console.log(`Found id: ${found}`);
const stringToEscape = "$(*^";
const regexWithInterpolatedString = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Dot)), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints(stringToEscape))), 1, null, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (Dot))])))));
const stringToEscapeAndMore = `a${stringToEscape}${stringToEscape}b`;
const escapedMatch = regexWithInterpolatedString.find(stringToEscapeAndMore) ?? panic();
console.log(escapedMatch.full.value);
const ownFullMatch = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Dot)), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("full", /** @type {RegexNode} */ (/** @type {unknown} */ (Dot)))))]))))).find("ab") ?? panic();
const ownFull = mappedGet(ownFullMatch.groups, "full").value;
console.log(`Own full: ${ownFull} vs ${ownFullMatch.full.value}`);
const comboLines = "It was the best\nof times.\r\n\rIt was the worst of times.";
{
  /** @type {readonly string[]} */
  const list = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("\n"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("\r"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("\n"))), 0, 1, false)))]))))]))))).split(comboLines);
  const length2 = list.length;
  let i2 = 0;
  while (i2 < length2) {
    const line = listedGet(/** @type {string[]} */ (list), i2);
    i2 = (i2 + 1) | 0;
    console.log(`${line};`);
  }
}
const abc = "abcbc";
const afterA = stringNext(abc, 0);
/** @type {string | null} */
let t$15;
{
  /** @type {Group | null} */
  let t$16;
  {
    const subject26 = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("b")))]))))).find(abc, afterA);
    t$16 = subject26 == null ? null : subject26.full;
  }
  const subject25 = t$16;
  t$15 = subject25 == null ? null : subject25.value;
}
const caret = t$15 ?? "-";
/** @type {string | null} */
let t$17;
{
  /** @type {Group | null} */
  let t$18;
  {
    const subject29 = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (WordBoundary)), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("b")))]))))).find(abc, afterA);
    t$18 = subject29 == null ? null : subject29.full;
  }
  const subject28 = t$18;
  t$17 = subject28 == null ? null : subject28.value;
}
const edge = t$17 ?? "-";
const later = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("b"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("c", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("c"))))))]))))).find(abc, stringNext(abc, afterA)) ?? panic();
const laterC = mappedGet(later.groups, "c");
console.log(`from 1: ^b ${caret}, \\bb ${edge}`);
console.log(`from 2: full at ${at(later.full.begin)}, c at ${at(laterC.begin)}`);
/** @type {Regex} */
let topBasic;
try {
  topBasic = /** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(65520, 65535)))])))).compiled();
} catch (failure12) {
  if (!(failure12 instanceof RegexError)) throw failure12;
  topBasic = panic("panic", failure12);
}
/** @type {boolean} */
let ffff;
try {
  ffff = /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("￿"))).found("￿");
} catch (failure13) {
  if (!(failure13 instanceof RegexError)) throw failure13;
  ffff = panic("panic", failure13);
}
console.log(`U+FFFF: ${topBasic.found("x￿")} ${ffff}`);
const named = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("x")))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("b", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("y")))))), 0, 1, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("c", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("z"))))))]))))).find("xz") ?? panic();
console.log(`groups: ${listedJoin(/** @type {string[]} */ (Object.freeze(Array.from(named.groups.keys()))), ",", (it) => it)}`);
showSplit(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("d", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(48, 57)))]), false))))))), "a1b2c");
showSplit(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("x", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("-")))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints(",")))]))))), "a-b,c");
showSplit(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("x"))), 0, null, false)))), "axb");
showSplit(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints(",")))), ",a,b,");
showSplit(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints(",")))), "");
showSplit(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("x"))), 0, null, false)))), "");
console.log(`replaced: [${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a")))).replace("ab", (m) => "")}]`);
const dotText = "a\rb\u2028c\x85d🌍";
/** @type {readonly string[]} */
const dots = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (Dot)), 1, null, false)))).split(dotText);
const t$21 = dots.length;
const t$22 = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (Dot)), /** @type {RegexNode} */ (/** @type {unknown} */ (End))]))))).found("🌍");
const t$23 = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (Dot)), /** @type {RegexNode} */ (/** @type {unknown} */ (End))]))))).found("\x85");
/** @type {string | null} */
let t$19;
{
  /** @type {Group | null} */
  let t$20;
  {
    const subject34 = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (Dot))).find("🌍");
    t$20 = subject34 == null ? null : subject34.full;
  }
  const subject33 = t$20;
  t$19 = subject33 == null ? null : subject33.value;
}
console.log(`dot: ${t$21} ${t$22} ${t$23} ${t$19 ?? "-"}`);
console.log(`end: ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), /** @type {RegexNode} */ (/** @type {unknown} */ (End))]))))).found("a\n")} ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), /** @type {RegexNode} */ (/** @type {unknown} */ (End))]))))).found("a")}`);
console.log(`digit: ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (Digit))).found("٣")} ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (Digit))]), false)))).found("٣")}`);
console.log(`word: ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (Word))).found("é")} ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (Word))]), true)))).found("é")}`);
console.log(`boundary: ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), /** @type {RegexNode} */ (/** @type {unknown} */ (WordBoundary))]))))).found("aπ")} ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (WordBoundary)), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("π")))]))))).found("π")}`);
const spaces = "\t\n\x0b\x0c\r     \u2028\u2029  　\ufeff";
console.log(`space: ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (Space)), 1, null, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (End))]))))).found(spaces)} ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (Space))]), false))), 1, null, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (End))]))))).found(spaces)} ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (Space))]), true)))).found(" ")}`);
const t$26 = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (Space))).found("\x0e\x85᠎\u200b");
/** @type {string | null} */
let t$24;
{
  /** @type {Group | null} */
  let t$25;
  {
    const subject37 = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (Space))]), true))), 1, null, false)))).find(" x　");
    t$25 = subject37 == null ? null : subject37.full;
  }
  const subject36 = t$25;
  t$24 = subject36 == null ? null : subject36.value;
}
console.log(`not space: ${t$26} ${t$24 ?? "-"}`);
showCaptures(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), 1, null, false)))))), 0, null, false)))), "aab");
showCaptures(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), 0, 1, false))), 0, null, false)))), "aab");
showCaptures(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("ab")))))), 1, null, false)))), "ababx");
showCaptures(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a")))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("b", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("b"))))))])))), 1, null, false)))), "abab");
showCaptures(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a")))))), 0, 1, false)))), "b");
showCaptures(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a")))))), 0, 1, false)))), "a");
showCaptures(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("key", /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(97, 122)))]), false))), 1, null, false)))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("="))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("value", /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(48, 57)))]), false))), 1, null, false)))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints(";")))])))), 0, null, false)))), "x=1;yy=22;");
showCaptures(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a")))))), 1, null, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("c")))])))), 1, null, false)))), "aacac");
showCaptures(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("outer", /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("inner", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(48, 57)))]), false)))))), 1, null, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints(",")))]))))))), 1, null, false)))), "1,23,");
showSplit(new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("-"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("d", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(48, 57)))]), false))))))])))), 1, null, false)))), "a-1-2b-3c");
const a = new CodePoints("a");
const b = new CodePoints("b");
/** @type {readonly Repeat[]} */
const rejected = Object.freeze([new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (optional(/** @type {RegexNode} */ (/** @type {unknown} */ (a)))))))), 0, null), oneOrMore(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (a)), /** @type {RegexNode} */ (/** @type {unknown} */ (optional(/** @type {RegexNode} */ (/** @type {unknown} */ (b)))))])))))))), oneOrMore(/** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (a))))), /** @type {RegexNode} */ (/** @type {unknown} */ (b))]))))), oneOrMore(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (a)), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("b", /** @type {RegexNode} */ (/** @type {unknown} */ (b)))))])))))))), oneOrMore(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("x"))), /** @type {RegexNode} */ (/** @type {unknown} */ (optional(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (a))))))))])))))]);
{
  const length3 = rejected.length;
  let i3 = 0;
  while (i3 < length3) {
    const node = listedGet(/** @type {Repeat[]} */ (rejected), i3);
    i3 = (i3 + 1) | 0;
    /** @type {string} */
    let problem;
    try {
      /** @type {RegexNode} */ (/** @type {unknown} */ (node)).compiled();
      problem = "compiled";
    } catch (e) {
      if (!(e instanceof RegexError)) throw e;
      problem = e instanceof RegexCaptureError ? /** @type {RegexCaptureError} */ (/** @type {unknown} */ (e)).problem : "other";
    }
    console.log(`rejected: ${problem}`);
  }
}
