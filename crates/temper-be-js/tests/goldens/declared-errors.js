import {
  BrokenPromise,
  CoreError,
  MissingKey,
  PromiseBuilder,
  adaptAwaiter,
  float64ToString,
  listedGet,
  listedJoin,
  listedMap,
  mapConstructor,
  mappedGet,
  namedErrors,
  pairConstructor,
  panic,
  runAsync,
  stringToInt32,
  type,
  withCause,
} from "@temperlang/core";

/**
 * @param {string} key
 * @returns {number}
 * @throws {NotFound}
 */
function lookup(key) {
  if (key === "a") {
    return 1;
  }
  if (key === "b") {
    return 2;
  }
  throw new NotFound(key);
}

/**
 * @param {string} a
 * @param {string} b
 * @returns {number}
 * @throws {NotFound}
 */
function sum(a, b) {
  const x = lookup(a);
  const y = lookup(b);
  return (x + y) | 0;
}

/**
 * @param {string} a
 * @param {string} b
 * @returns {string}
 */
function shown(a, b) {
  /** @type {number} */
  let total;
  /** @type {NotFound | null} */
  let caught = null;
  /** @type {number | null} */
  let held = null;
  try {
    held = sum(a, b);
  } catch (failure) {
    if (!(failure instanceof NotFound)) throw failure;
    caught = failure;
  }
  if (held == null) {
    const e = /** @type {NotFound} */ (caught);
    return `no ${e.key}`;
  } else {
    total = held;
  }
  return total.toString();
}

/**
 * @param {string} key
 * @returns {string}
 */
function made(key) {
  /** @type {Lookups} */
  let l;
  /** @type {NotFound | null} */
  let caught = null;
  /** @type {Lookups | null} */
  let held = null;
  try {
    held = new Lookups(key);
  } catch (failure) {
    if (!(failure instanceof NotFound)) throw failure;
    caught = failure;
  }
  if (held == null) {
    const e = /** @type {NotFound} */ (caught);
    return `no ${e.key}`;
  } else {
    l = held;
  }
  return `${l.first} ${l.second}`;
}

/**
 * @param {string} text
 * @returns {number}
 * @throws {BadSign}
 */
function sign(text) {
  {
    if (text === "+") {
      return 1;
    } else if (text === "-") {
      return -1;
    } else {
      throw new BadSign(text);
    }
  }
}

/**
 * @param {string} text
 * @returns {number}
 * @throws {SignError}
 */
function parseSign(text) {
  if (text === "") {
    throw new EmptyText();
  }
  return sign(text);
}

/**
 * @param {SignError} e
 * @returns {string}
 */
function describe(e) {
  {
    if (e instanceof EmptyText) {
      return "empty";
    } else if (e instanceof BadSign) {
      return `bad sign ${/** @type {BadSign} */ (e).text}`;
    } else {
      panic();
    }
  }
}

/**
 * @param {NotFound} p
 * @returns {number}
 * @throws {NotFound}
 */
function rethrown(p) {
  throw p;
}

/**
 * @param {string} name
 * @returns {number}
 * @throws {ConfigError}
 */
function setting(name) {
  try {
    return lookup(name);
  } catch (e) {
    if (!(e instanceof NotFound)) throw e;
    throw withCause(new ConfigError(`${name}: missing ${e.key}`), e);
  }
}

/**
 * @param {string} key
 * @returns {Stepper}
 * @throws {NotFound}
 */
function stepper(key) {
  lookup(key);
  return (f) => f(10);
}

/**
 * @param {Step} f
 * @returns {number}
 */
function once(f) {
  return f(1);
}

/**
 * @param {number} x
 * @returns {number}
 */
function twice(x) {
  return Math.imul(x, 2);
}

/**
 * @param {string} a
 * @param {string} b
 * @returns {string}
 */
function pair(a, b) {
  try {
    const x = lookup(a);
    /** @type {number} */
    let y;
    try {
      y = lookup(b);
    } catch (e$) {
      if (!(e$ instanceof NotFound)) throw e$;
      y = 0;
    }
    return `${x}+${y}`;
  } catch (e) {
    if (!(e instanceof NotFound)) throw e;
    return `outer ${e.key}`;
  }
}

/**
 * @param {Map<string, string>} m
 * @param {string} key
 * @returns {number}
 * @throws {CoreError}
 */
function parsedAt(m, key) {
  const text = mappedGet(m, key);
  return stringToInt32(text, null);
}

/**
 * @param {Map<string, string>} m
 * @param {string} key
 * @returns {string}
 */
function parsedOr(m, key) {
  try {
    return parsedAt(m, key).toString();
  } catch (e) {
    if (!(e instanceof CoreError)) throw e;
    return e instanceof MissingKey ? "missing" : "bad";
  }
}

/**
 * @param {readonly string[]} keys
 * @returns {string}
 * @throws {NotFound}
 */
function joined(keys) {
  /**
   * @param {number} i
   * @returns {string}
   * @throws {NotFound}
   */
  function add(i) {
    if (i >= keys.length) {
      return "";
    }
    return `${lookup(listedGet(/** @type {string[]} */ (keys), i))}${add((i + 1) | 0)}`;
  }
  return add(0);
}

/**
 * @param {number} n
 * @param {string} key
 * @returns {string}
 * @throws {NotFound}
 */
function parity(n, key) {
  /**
   * @param {number} k
   * @returns {number}
   * @throws {NotFound}
   */
  function even(k) {
    if (k === 0) {
      return lookup(key);
    } else {
      return odd((k - 1) | 0);
    }
  }
  /**
   * @param {number} k2
   * @returns {number}
   * @throws {NotFound}
   */
  function odd(k2) {
    if (k2 === 0) {
      return -lookup(key) | 0;
    } else {
      return even((k2 - 1) | 0);
    }
  }
  /** @type {readonly number[]} */
  const both = listedMap(/** @type {number[]} */ (Object.freeze([n, (n + 1) | 0])), even);
  return `${listedGet(/** @type {number[]} */ (both), 0)},${listedGet(/** @type {number[]} */ (both), 1)}`;
}

/**
 * @param {string} key
 * @returns {string}
 */
function parityOf(key) {
  try {
    return parity(3, key);
  } catch (e) {
    if (!(e instanceof NotFound)) throw e;
    return `no ${e.key}`;
  }
}

/**
 * @returns {number}
 * @throws {Detailed}
 */
function detailed() {
  throw new Detailed(4, "src", "trace", "help");
}

/**
 * @param {string} key
 * @returns {number}
 * @throws {NotFound}
 */
function noted(key) {
  console.log(`looking up ${key}`);
  return lookup(key);
}

class DeclaredErrorsError extends Error {}

namedErrors(DeclaredErrorsError);

class NotFound extends DeclaredErrorsError {
  /** @type {string} */
  #key;

  /** @param {string} key */
  constructor(key) {
    super();
    this.#key = key;
  }

  /** @returns {string} */
  get key() {
    return this.#key;
  }

  /** @returns {string} */
  get message() {
    return `not found (key: ${this.#key})`;
  }
}

class Lookups extends type() {
  /** @type {number} */
  #first;
  /** @type {number} */
  #second;

  /**
   * @param {string} key
   * @throws {NotFound}
   */
  constructor(key) {
    super();
    this.#first = lookup("a");
    this.#second = lookup(key);
  }

  /** @returns {number} */
  get first() {
    return this.#first;
  }

  /** @returns {number} */
  get second() {
    return this.#second;
  }
}

class Unready extends type() {
  /** @type {number} */
  #value;

  /** @throws {NotFound} */
  constructor() {
    super();
    this.#value = lookup("u");
  }

  /** @returns {number} */
  get value() {
    return this.#value;
  }
}

class SignError extends Error {}

namedErrors(SignError);

class EmptyText extends SignError {
  /** @returns {string} */
  get message() {
    return "empty text";
  }
}

class BadSign extends SignError {
  /** @type {string} */
  #text;

  /** @param {string} text */
  constructor(text) {
    super();
    this.#text = text;
  }

  /** @returns {string} */
  get text() {
    return this.#text;
  }

  /** @returns {string} */
  get message() {
    return `bad sign (text: ${this.#text})`;
  }
}

class ConfigError extends DeclaredErrorsError {
  /** @type {string} */
  #setting;

  /** @param {string} setting */
  constructor(setting) {
    super();
    this.#setting = setting;
  }

  /** @returns {string} */
  get setting() {
    return this.#setting;
  }

  /** @returns {string} */
  get message() {
    return `config error (setting: ${this.#setting})`;
  }
}

/**
 * @callback Step
 * @param {number} x
 * @returns {number}
 */

/**
 * @callback Stepper
 * @param {Step} f
 * @returns {number}
 */

class Retry extends DeclaredErrorsError {
  /** @type {number} */
  #status;
  /** @type {boolean} */
  #again;

  /**
   * @param {{ status: number, again: boolean }} props
   * @returns {Retry}
   */
  static new(props) {
    return new Retry(props.status, props.again);
  }

  /**
   * @param {number} status
   * @param {boolean} again
   */
  constructor(status, again) {
    super();
    this.#status = status;
    this.#again = again;
  }

  /** @returns {number} */
  get status() {
    return this.#status;
  }

  /** @returns {boolean} */
  get again() {
    return this.#again;
  }

  /** @returns {string} */
  get message() {
    return `retry (status: ${this.#status}, again: ${this.#again})`;
  }
}

class Range extends DeclaredErrorsError {
  /** @type {number} */
  #low;
  /** @type {number} */
  #high;
  /** @type {string} */
  #secret;
  /** @type {string | null} */
  #note;

  /**
   * @param {{ low: number, high: number, secret: string }} props
   * @returns {Range}
   */
  static new(props) {
    return new Range(props.low, props.high, props.secret);
  }

  /**
   * @param {number} low
   * @param {number} high
   * @param {string} secret
   */
  constructor(low, high, secret) {
    super();
    this.#low = low;
    this.#high = high;
    this.#secret = secret;
    this.#note = null;
  }

  /** @returns {number} */
  get low() {
    return this.#low;
  }

  /** @returns {number} */
  get high() {
    return this.#high;
  }

  /** @returns {string | null} */
  get note() {
    return this.#note;
  }

  /** @returns {boolean} */
  get hasSecret() {
    return !!this.#secret;
  }

  /** @returns {string} */
  get message() {
    return `range (low: ${this.#low}, high: ${float64ToString(this.#high)}, note: ${this.#note == null ? "null" : this.#note})`;
  }
}

class Wrapped extends DeclaredErrorsError {
  /** @type {NotFound} */
  #inner;
  /** @type {DeclaredErrorsError} */
  #any;
  /** @type {DeclaredErrorsError | null} */
  #maybe;
  /** @type {readonly number[]} */
  #all;

  /**
   * @param {{ inner: NotFound, any: DeclaredErrorsError, maybe: DeclaredErrorsError | null, all: readonly number[] }} props
   * @returns {Wrapped}
   */
  static new(props) {
    return new Wrapped(props.inner, props.any, props.maybe, props.all);
  }

  /**
   * @param {NotFound} inner
   * @param {DeclaredErrorsError} any
   * @param {DeclaredErrorsError | null} maybe
   * @param {readonly number[]} all
   */
  constructor(inner, any, maybe, all) {
    super();
    this.#inner = inner;
    this.#any = any;
    this.#maybe = maybe;
    this.#all = all;
  }

  /** @returns {NotFound} */
  get inner() {
    return this.#inner;
  }

  /** @returns {DeclaredErrorsError} */
  get any() {
    return this.#any;
  }

  /** @returns {DeclaredErrorsError | null} */
  get maybe() {
    return this.#maybe;
  }

  /** @returns {readonly number[]} */
  get all() {
    return this.#all;
  }

  /** @returns {string} */
  get message() {
    return `wrapped (inner: NotFound, any: ${this.#any instanceof NotFound ? "NotFound" : this.#any instanceof ConfigError ? "ConfigError" : this.#any instanceof Retry ? "Retry" : this.#any instanceof Range ? "Range" : this.#any instanceof Wrapped ? "Wrapped" : this.#any instanceof Unexpected ? "Unexpected" : this.#any instanceof Labeled ? "Labeled" : this.#any instanceof Detailed ? "Detailed" : "DeclaredErrorsError"}, maybe: ${this.#maybe == null ? "null" : this.#maybe instanceof NotFound ? "NotFound" : this.#maybe instanceof ConfigError ? "ConfigError" : this.#maybe instanceof Retry ? "Retry" : this.#maybe instanceof Range ? "Range" : this.#maybe instanceof Wrapped ? "Wrapped" : this.#maybe instanceof Unexpected ? "Unexpected" : this.#maybe instanceof Labeled ? "Labeled" : this.#maybe instanceof Detailed ? "Detailed" : "DeclaredErrorsError"}, all: List)`;
  }
}

class SyntaxProblem extends DeclaredErrorsError {}

class Unexpected extends SyntaxProblem {
  /** @type {number} */
  #offset;
  /** @type {string} */
  #message;

  /**
   * @param {{ offset: number, message: string }} props
   * @returns {Unexpected}
   */
  static new(props) {
    return new Unexpected(props.offset, props.message);
  }

  /**
   * @param {number} offset
   * @param {string} message
   */
  constructor(offset, message) {
    super();
    this.#offset = offset;
    this.#message = message;
  }

  /** @returns {number} */
  get offset() {
    return this.#offset;
  }

  /** @returns {string} */
  get message() {
    return this.#message;
  }
}

class Labeled extends DeclaredErrorsError {
  /** @type {number} */
  #code;

  /** @param {number} code */
  constructor(code) {
    super();
    this.#code = code;
  }

  /** @returns {number} */
  get code() {
    return this.#code;
  }

  /** @returns {string} */
  toString() {
    return `labeled ${this.#code}`;
  }

  /** @returns {string} */
  get message() {
    return `labeled (code: ${this.#code})`;
  }
}

class Keyed extends type() {
  /** @type {string} */
  #key;

  /** @param {string} key */
  constructor(key) {
    super();
    this.#key = key;
  }

  /** @returns {string} */
  get key() {
    return this.#key;
  }

  /**
   * @param {number} n
   * @returns {number}
   * @throws {NotFound}
   */
  deep(n) {
    const self = this;
    /**
     * @param {number} k
     * @returns {number}
     * @throws {NotFound}
     */
    function down(k) {
      if (k <= 0) {
        return lookup(self.#key);
      } else {
        return (up((k - 1) | 0) + 1) | 0;
      }
    }
    /**
     * @param {number} k2
     * @returns {number}
     * @throws {NotFound}
     */
    function up(k2) {
      return down((k2 - 1) | 0);
    }
    return down(n);
  }
}

class Detailed extends DeclaredErrorsError {
  /** @type {number} */
  #data;
  /** @type {string} */
  #source;
  /** @type {string} */
  #stackTrace;
  /** @type {string} */
  #helpLink;

  /**
   * @param {{ data: number, source: string, stackTrace: string, helpLink: string }} props
   * @returns {Detailed}
   */
  static new(props) {
    return new Detailed(props.data, props.source, props.stackTrace, props.helpLink);
  }

  /**
   * @param {number} data
   * @param {string} source
   * @param {string} stackTrace
   * @param {string} helpLink
   */
  constructor(data, source, stackTrace, helpLink) {
    super();
    this.#data = data;
    this.#source = source;
    this.#stackTrace = stackTrace;
    this.#helpLink = helpLink;
  }

  /** @returns {number} */
  get data() {
    return this.#data;
  }

  /** @returns {string} */
  get source() {
    return this.#source;
  }

  /** @returns {string} */
  get stackTrace() {
    return this.#stackTrace;
  }

  /** @returns {string} */
  get helpLink() {
    return this.#helpLink;
  }

  /** @returns {string} */
  getCause() {
    return `${this.#source}:${this.#data}`;
  }

  /** @returns {string} */
  get message() {
    return `detailed (data: ${this.#data}, source: ${this.#source}, stackTrace: ${this.#stackTrace}, helpLink: ${this.#helpLink})`;
  }
}

/** @type {number} */
let found;
try {
  found = lookup("a");
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  found = -1;
}
/** @type {number} */
let missing;
try {
  missing = lookup("z");
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  missing = -1;
}
console.log(`${found} ${missing}`);
/** @type {number} */
let n;
try {
  n = lookup("q");
} catch (e) {
  if (!(e instanceof NotFound)) throw e;
  console.log(`not found: ${e.key}`);
  n = 0;
}
/** @type {number} */
let m;
try {
  m = lookup("b");
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  m = -1;
}
console.log(`${n} ${m}`);
console.log(`${shown("a", "b")} ${shown("a", "x")} ${shown("y", "z")}`);
/** @type {number | null} */
let t$0;
{
  /** @type {Unready | null} */
  let subject2;
  try {
    subject2 = new Unready();
  } catch (e2) {
    if (!(e2 instanceof NotFound)) throw e2;
    console.log(`unready: no ${e2.key}`);
    subject2 = null;
  }
  t$0 = subject2 == null ? null : subject2.value;
}
const unready = t$0 ?? -1;
console.log(`${made("b")}, ${made("x")}, ${unready}`);
{
  /** @type {readonly string[]} */
  const list = Object.freeze(["+", "-", "", "x"]);
  const length = list.length;
  let i = 0;
  while (i < length) {
    const t = listedGet(/** @type {string[]} */ (list), i);
    i = (i + 1) | 0;
    /** @type {number} */
    let s;
    /** @type {SignError | null} */
    let caught = null;
    /** @type {number | null} */
    let held = null;
    try {
      held = parseSign(t);
    } catch (failure) {
      if (!(failure instanceof SignError)) throw failure;
      caught = failure;
    }
    if (held == null) {
      const e3 = /** @type {SignError} */ (caught);
      console.log(describe(e3));
      continue;
    } else {
      s = held;
    }
    console.log(s.toString());
  }
}
/** @type {number} */
let code;
try {
  code = parseSign("?");
} catch (e4) {
  if (!(e4 instanceof SignError)) throw e4;
  code = e4 instanceof EmptyText ? 0 : e4 instanceof BadSign ? 9 : panic();
}
console.log(code.toString());
let kept = new NotFound("none");
/** @type {number} */
let v;
try {
  v = lookup("k");
} catch (e5) {
  if (!(e5 instanceof NotFound)) throw e5;
  kept = e5;
  v = -1;
}
/** @type {readonly NotFound[]} */
const problems = Object.freeze([new NotFound("x"), kept]);
console.log(`${v} ${listedJoin(/** @type {NotFound[]} */ (problems), ",", (p) => p.key)}`);
/** @type {number} */
let w;
try {
  w = rethrown(kept);
} catch (e6) {
  if (!(e6 instanceof NotFound)) throw e6;
  console.log(`again ${e6.key}`);
  w = 0;
}
/** @type {number} */
let port;
try {
  port = setting("port");
} catch (e7) {
  if (!(e7 instanceof ConfigError)) throw e7;
  console.log(e7.setting);
  port = -1;
}
/** @type {number} */
let first;
try {
  first = setting("a");
} catch (e$) {
  if (!(e$ instanceof ConfigError)) throw e$;
  first = -1;
}
console.log(`${port} ${first}`);
/** @type {Stepper} */
let t$1;
try {
  t$1 = stepper("z");
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  t$1 = once;
}
const called = t$1((x) => (x + 1) | 0);
/** @type {Stepper} */
let t$2;
try {
  t$2 = stepper("a");
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  t$2 = once;
}
const calledOrElse = t$2((x) => (x + 1) | 0);
/** @type {string} */
let t$3;
try {
  t$3 = lookup("z").toString();
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  t$3 = "";
}
const empty_ = !t$3;
/** @type {number} */
let t$4;
try {
  t$4 = lookup("z");
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  t$4 = 4;
}
const argued = twice(t$4);
/** @type {number} */
let t$5;
try {
  t$5 = lookup("b");
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  t$5 = 0;
}
/** @type {number} */
let t$6;
try {
  t$6 = lookup("z");
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  t$6 = 5;
}
const summed = (t$5 + t$6) | 0;
const t$8 = called;
const t$9 = calledOrElse;
const t$10 = empty_;
const t$11 = argued;
const t$12 = summed;
/** @type {string} */
let t$7;
try {
  t$7 = lookup("z").toString();
} catch (e8) {
  if (!(e8 instanceof NotFound)) throw e8;
  t$7 = e8.key;
}
console.log(`${t$8} ${t$9} ${t$10} ${t$11} ${t$12} <${t$7}>`);
console.log(`${pair("a", "z")} ${pair("z", "a")}`);
let total = 0;
{
  /** @type {readonly string[]} */
  const list2 = Object.freeze(["a", "b", "c", "a"]);
  const length2 = list2.length;
  let i2 = 0;
  while (i2 < length2) {
    const k = listedGet(/** @type {string[]} */ (list2), i2);
    i2 = (i2 + 1) | 0;
    const t$14 = total;
    /** @type {number} */
    let t$13;
    {
      /** @type {number} */
      let t2;
      /** @type {number | null} */
      let held2 = null;
      try {
        held2 = lookup(k);
      } catch (e$) {
        if (!(e$ instanceof NotFound)) throw e$;
      }
      if (held2 == null) {
        break;
      } else {
        t2 = held2;
      }
      t$13 = t2;
    }
    total = (t$14 + t$13) | 0;
  }
}
console.log(total.toString());
/** @type {Map<string, string>} */
const digits = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("a", "12"), pairConstructor("b", "x")])));
console.log(`${parsedOr(digits, "a")} ${parsedOr(digits, "b")} ${parsedOr(digits, "c")}`);
console.log(new Retry(503, true).message);
const range = new Range(1, 3.0, "s");
console.log(`${range.message}, secret ${range.hasSecret}`);
const wrapped = new Wrapped(new NotFound("z"), new Retry(1, false), new NotFound("y"), Object.freeze([1]));
console.log(`${wrapped.message}, of ${wrapped.inner.key} ${wrapped.all.length}`);
const unexpected = new Unexpected(4, "unexpected `)`");
const problem = unexpected;
const anyError = unexpected;
console.log(`${unexpected.message} at ${unexpected.offset}; ${problem.message}; ${anyError.message}`);
const labeled = new Labeled(7);
const labeledError = labeled;
console.log(`${labeled.message}; ${labeledError.message}; ${labeled.toString()}; ${labeled.toString()}`);
/** @type {string} */
let t$15;
try {
  t$15 = joined(Object.freeze(["a", "b", "a"]));
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  t$15 = "?";
}
/** @type {string} */
let t$16;
try {
  t$16 = joined(Object.freeze(["a", "q"]));
} catch (e9) {
  if (!(e9 instanceof NotFound)) throw e9;
  t$16 = `no ${e9.key}`;
}
console.log(`${t$15} ${t$16}`);
const t$18 = parityOf("b");
const t$19 = parityOf("p");
/** @type {number} */
let t$17;
try {
  t$17 = new Keyed("a").deep(4);
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  t$17 = -1;
}
/** @type {number} */
let t$20;
try {
  t$20 = new Keyed("k").deep(4);
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
  t$20 = -1;
}
console.log(`${t$18} ${t$19} ${t$17} ${t$20}`);
/** @type {number} */
let details;
try {
  details = detailed();
} catch (e10) {
  if (!(e10 instanceof Detailed)) throw e10;
  console.log(`${e10.data} ${e10.source} ${e10.stackTrace} ${e10.helpLink} ${e10.getCause()}`);
  details = 0;
}
try {
  noted("z");
} catch (e$) {
  if (!(e$ instanceof NotFound)) throw e$;
}
try {
  noted("a");
} catch (e11) {
  if (!(e11 instanceof NotFound)) throw e11;
  console.log(`missing ${e11.key}`);
}
try {
  noted("y");
} catch (e12) {
  if (!(e12 instanceof NotFound)) throw e12;
  console.log(`missing ${e12.key}`);
}
/** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
const ready = new PromiseBuilder();
/** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
const later = new PromiseBuilder();

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn4(doAwait) {
  /** @type {number} */
  let before;
  try {
    before = lookup("x");
  } catch (e$) {
    if (!(e$ instanceof NotFound)) throw e$;
    before = -2;
  }
  try {
    noted("w");
  } catch (e$) {
    if (!(e$ instanceof NotFound)) throw e$;
  }
  /** @type {number} */
  let r;
  try {
    r = yield doAwait(ready.promise);
  } catch (e$) {
    if (!(e$ instanceof BrokenPromise)) throw e$;
    r = -3;
  }
  /** @type {number} */
  let m;
  try {
    m = lookup("v");
  } catch (e$) {
    if (!(e$ instanceof NotFound)) throw e$;
    m = -2;
  }
  /** @type {number} */
  let c;
  try {
    c = lookup("u");
  } catch (e) {
    if (!(e instanceof NotFound)) throw e;
    console.log(`async missing ${e.key}`);
    c = -1;
  }
  try {
    noted("t");
  } catch (e$) {
    if (!(e$ instanceof NotFound)) throw e$;
  }
  try {
    noted("s");
  } catch (e2) {
    if (!(e2 instanceof NotFound)) throw e2;
    console.log(`async missing ${e2.key}`);
  }
  console.log(`async ${before} ${r} ${m} ${c}`);
  /** @type {number} */
  let around;
  try {
    const a = yield doAwait(ready.promise);
    around = lookup(`r${a}`);
  } catch (e3) {
    if (!(e3 instanceof CoreError || e3 instanceof DeclaredErrorsError)) throw e3;
    {
      if (e3 instanceof NotFound) {
        console.log(`around missing ${/** @type {NotFound} */ (/** @type {unknown} */ (e3)).key}`);
      } else {
        console.log("around other");
      }
    }
    around = -1;
  }
  /** @type {number} */
  let waited;
  try {
    waited = lookup("q");
  } catch (e4) {
    if (!(e4 instanceof NotFound)) throw e4;
    console.log(`waiting, missing ${e4.key}`);
    /** @type {number} */
    let t$21;
    try {
      t$21 = yield doAwait(later.promise);
    } catch (e$) {
      if (!(e$ instanceof BrokenPromise)) throw e$;
      t$21 = -9;
    }
    waited = t$21;
  }
  console.log(`async ${around} ${waited}`);
}

runAsync(adaptAwaiter(fn4));
ready.complete(5);
later.complete(7);
