import {
  MissingKey,
  listedGet,
  listedJoin,
  mappedGet,
  mappedGetOr,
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
  RegexNode,
  Repeat,
  Sequence,
  Space,
  Word,
  WordBoundary,
  entire,
  oneOrMore,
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

const regex = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (oneOrMore(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints("ab")))]))))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("c")))])))).compiled();
const full = entire(regex.data).compiled();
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
const catcher = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), 1, null, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("intro", /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("b"))), 1, null, false)))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("c"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("option1", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("d")))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("alphaOption2", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("e"))))))])))), 1, null, false)))])))).compiled();
const text = "🌍aaabbceef";
const match = catcher.find(text) ?? panic();
checkGroup(match.full);
checkGroup(mappedGet(match.groups, "intro"));
checkGroup(mappedGet(match.groups, "alphaOption2"));
const thing = /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(97, 122)))]), false))), 1, null, false))).compiled();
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
const or = /** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("ab"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("bc")))])))).compiled().data;
const option1 = "ab";
const option2 = "bc";
const optionNone = "cb";
console.log(`or option 1: ${or.found(option1)}`);
console.log(`or option 2: ${or.found(option2)}`);
console.log(`or option none: ${or.found(optionNone)}`);
const begin = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a")))])))).compiled();
const beginsWithATrue = "ab";
const beginsWithAFalse = "bab";
console.log(`begin true: ${begin.found(beginsWithATrue)}`);
console.log(`begin false: ${begin.found(beginsWithAFalse)}`);
const negatedBasic = entire(/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(97, 99)))]), true)))])))).compiled().data).compiled();
const nbTrue = "a🌍";
const nbFalse = "ac";
console.log(`negated basic true: ${negatedBasic.found(nbTrue)}`);
console.log(`negated basic false: ${negatedBasic.found(nbFalse)}`);
const simplerLines = "It was the best of times.\nIt was the worst of times.";
/** @type {string | null} */
let t$2;
{
  /** @type {Group | null} */
  let t$3;
  {
    const subject9 = /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([]), true))), 1, null, false))).compiled().find(simplerLines);
    t$3 = subject9 == null ? null : subject9.full;
  }
  const subject8 = t$3;
  t$2 = subject8 == null ? null : subject8.value;
}
console.log(t$2 ?? "-");
/** @type {string | null} */
let t$4;
{
  /** @type {Group | null} */
  let t$5;
  {
    const subject12 = /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([]), false))), 1, null, false))).compiled().find(simplerLines);
    t$5 = subject12 == null ? null : subject12.full;
  }
  const subject11 = t$5;
  t$4 = subject11 == null ? null : subject11.value;
}
console.log(t$4 ?? "-");
const notLow = /** @type {RegexNode} */ (/** @type {unknown} */ (oneOrMore(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(0, 47)))]), true)))))).compiled();
/** @type {string | null} */
let t$6;
{
  /** @type {Group | null} */
  let t$7;
  {
    const subject15 = notLow.find("-/a🌍-");
    t$7 = subject15 == null ? null : subject15.full;
  }
  const subject14 = t$7;
  t$6 = subject14 == null ? null : subject14.value;
}
console.log(`not low: ${t$6 ?? "-"}`);
/** @type {string | null} */
let t$8;
{
  /** @type {Group | null} */
  let t$9;
  {
    const subject18 = /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints("\t"))), /** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints("\n"))), /** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints(" "))), /** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints(">")))]), true))), 1, null, false))).compiled().find("ab>c");
    t$9 = subject18 == null ? null : subject18.full;
  }
  const subject17 = t$9;
  t$8 = subject17 == null ? null : subject17.value;
}
console.log(`not space or >: ${t$8 ?? "-"}`);
const idStart = /** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(97, 122))), /** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(65, 90))), /** @type {CodePart} */ (/** @type {unknown} */ (new CodePoints("_")))]), false))).compiled().data;
const idContinue = new Or(Object.freeze([idStart, /** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(48, 57)))]), false))).compiled().data]));
const word = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (WordBoundary)), idStart, /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (idContinue)), 0, null))), /** @type {RegexNode} */ (/** @type {unknown} */ (WordBoundary))])))).compiled();
const expected = "def_456";
/** @type {string | null} */
let t$10;
{
  /** @type {Group | null} */
  let t$11;
  {
    const subject21 = word.find(`123_abc ${expected} ghi_789`);
    t$11 = subject21 == null ? null : subject21.full;
  }
  const subject20 = t$11;
  t$10 = subject20 == null ? null : subject20.value;
}
const found = t$10 ?? "-";
console.log(`Found id: ${found}`);
const stringToEscape = "$(*^";
const regexWithInterpolatedString = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Dot)), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints(stringToEscape))), 1, null, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (Dot))])))).compiled();
const stringToEscapeAndMore = `a${stringToEscape}${stringToEscape}b`;
const escapedMatch = regexWithInterpolatedString.find(stringToEscapeAndMore) ?? panic();
console.log(escapedMatch.full.value);
const ownFullMatch = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Dot)), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("full", /** @type {RegexNode} */ (/** @type {unknown} */ (Dot)))))])))).compiled().find("ab") ?? panic();
const ownFull = mappedGet(ownFullMatch.groups, "full").value;
console.log(`Own full: ${ownFull} vs ${ownFullMatch.full.value}`);
const comboLines = "It was the best\nof times.\r\n\rIt was the worst of times.";
{
  /** @type {readonly string[]} */
  const list = /** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("\n"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("\r"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("\n"))), 0, 1, false)))]))))])))).compiled().split(comboLines);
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
let t$12;
{
  /** @type {Group | null} */
  let t$13;
  {
    const subject26 = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("b")))])))).compiled().find(abc, afterA);
    t$13 = subject26 == null ? null : subject26.full;
  }
  const subject25 = t$13;
  t$12 = subject25 == null ? null : subject25.value;
}
const caret = t$12 ?? "-";
/** @type {string | null} */
let t$14;
{
  /** @type {Group | null} */
  let t$15;
  {
    const subject29 = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (WordBoundary)), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("b")))])))).compiled().find(abc, afterA);
    t$15 = subject29 == null ? null : subject29.full;
  }
  const subject28 = t$15;
  t$14 = subject28 == null ? null : subject28.value;
}
const edge = t$14 ?? "-";
const later = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("b"))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("c", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("c"))))))])))).compiled().find(abc, stringNext(abc, afterA)) ?? panic();
const laterC = mappedGet(later.groups, "c");
console.log(`from 1: ^b ${caret}, \\bb ${edge}`);
console.log(`from 2: full at ${at(later.full.begin)}, c at ${at(laterC.begin)}`);
const topBasic = /** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(65520, 65535)))])))).compiled();
console.log(`U+FFFF: ${topBasic.found("x￿")} ${/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("￿"))).found("￿")}`);
const named = /** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("x")))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("b", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("y")))))), 0, 1, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("c", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("z"))))))])))).compiled().find("xz") ?? panic();
console.log(`groups: ${listedJoin(/** @type {string[]} */ (Object.freeze(Array.from(named.groups.keys()))), ",", (it) => it)}`);
showSplit(/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("d", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(48, 57)))]), false)))))).compiled(), "a1b2c");
showSplit(/** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("x", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("-")))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints(",")))])))).compiled(), "a-b,c");
showSplit(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("x"))), 0, null, false))).compiled(), "axb");
showSplit(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints(","))).compiled(), ",a,b,");
showSplit(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints(","))).compiled(), "");
showSplit(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("x"))), 0, null, false))).compiled(), "");
console.log(`replaced: [${/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))).compiled().replace("ab", (m) => "")}]`);
const dotText = "a\rb\u2028c\x85d🌍";
/** @type {readonly string[]} */
const dots = /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (Dot)), 1, null, false))).compiled().split(dotText);
/** @type {string | null} */
let t$16;
{
  /** @type {Group | null} */
  let t$17;
  {
    const subject34 = /** @type {RegexNode} */ (/** @type {unknown} */ (Dot)).compiled().find("🌍");
    t$17 = subject34 == null ? null : subject34.full;
  }
  const subject33 = t$17;
  t$16 = subject33 == null ? null : subject33.value;
}
console.log(`dot: ${dots.length} ${/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (Dot)), /** @type {RegexNode} */ (/** @type {unknown} */ (End))])))).compiled().found("🌍")} ${/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (Dot)), /** @type {RegexNode} */ (/** @type {unknown} */ (End))])))).compiled().found("\x85")} ${t$16 ?? "-"}`);
console.log(`end: ${/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), /** @type {RegexNode} */ (/** @type {unknown} */ (End))])))).compiled().found("a\n")} ${/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), /** @type {RegexNode} */ (/** @type {unknown} */ (End))])))).compiled().found("a")}`);
console.log(`digit: ${/** @type {RegexNode} */ (/** @type {unknown} */ (Digit)).compiled().found("٣")} ${/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (Digit))]), false))).compiled().found("٣")}`);
console.log(`word: ${/** @type {RegexNode} */ (/** @type {unknown} */ (Word)).compiled().found("é")} ${/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (Word))]), true))).compiled().found("é")}`);
console.log(`boundary: ${/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a"))), /** @type {RegexNode} */ (/** @type {unknown} */ (WordBoundary))])))).compiled().found("aπ")} ${/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (WordBoundary)), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("π")))])))).compiled().found("π")}`);
const spaces = "\t\n\x0b\x0c\r     \u2028\u2029  　\ufeff";
console.log(`space: ${/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (Space)), 1, null, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (End))])))).compiled().found(spaces)} ${/** @type {RegexNode} */ (/** @type {unknown} */ (new Sequence(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (Begin)), /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (Space))]), false))), 1, null, false))), /** @type {RegexNode} */ (/** @type {unknown} */ (End))])))).compiled().found(spaces)} ${/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (Space))]), true))).compiled().found(" ")}`);
/** @type {string | null} */
let t$18;
{
  /** @type {Group | null} */
  let t$19;
  {
    const subject37 = /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (Space))]), true))), 1, null, false))).compiled().find(" x　");
    t$19 = subject37 == null ? null : subject37.full;
  }
  const subject36 = t$19;
  t$18 = subject36 == null ? null : subject36.value;
}
console.log(`not space: ${/** @type {RegexNode} */ (/** @type {unknown} */ (Space)).compiled().found("\x0e\x85᠎\u200b")} ${t$18 ?? "-"}`);
const repeated = /** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new Or(Object.freeze([/** @type {RegexNode} */ (/** @type {unknown} */ (new Capture("a", /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("a")))))), /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("b")))])))), 1, null, false))).compiled().find("ab") ?? panic();
console.log(`repeated: ${mappedGetOr(repeated.groups, "a", repeated.full).value}`);
