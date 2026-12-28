import {
  PromiseBuilder,
  adaptAwaiter,
  bubble,
  panic,
  runAsync,
  type,
} from "@temperlang/core";

/**
 * @param {Box} b
 * @returns {Box}
 */
function grown(b) {
  return new Box((b.w + 1) | 0, b.h, b.label);
}

/**
 * @param {Sized} s
 * @returns {number}
 */
function areaOf(s) {
  return s.area();
}

/**
 * @param {string} s
 * @param {number} n
 * @returns {number}
 */
function said(s, n) {
  console.log(s);
  return n;
}

/**
 * @param {number} x
 * @param {Box} b
 * @returns {string}
 */
function both(x, b) {
  return `${x} ${b.toString()}`;
}

/**
 * @param {Box} b
 * @param {number} n
 * @returns {number}
 */
function widths(b, n) {
  let t = b;
  {
    let i = 0;
    while (i < n) {
      /** @type {Box} */
      let t$0;
      {
        const spread = t;
        t$0 = new Box(t.h, (t.w + 1) | 0, spread.label);
      }
      t = t$0;
      i = (i + 1) | 0;
    }
  }
  while (true) {
    /** @type {Box} */
    let t$1;
    {
      const spread2 = t;
      t$1 = new Box(spread2.w, 1, spread2.label);
    }
    if (t$1.area() >= 9) {
      break;
    }
    /** @type {Box} */
    let t$2;
    {
      const spread = t;
      t$2 = new Box((t.w + 1) | 0, spread.h, spread.label);
    }
    t = t$2;
  }
  {
    let i = 0;
    while (i < 2) {
      /** @type {Box} */
      let t$3;
      {
        const spread = t;
        const arg = said("h", t.w);
        const arg2 = said("w", t.h);
        const arg3 = spread.label;
        t$3 = new Box(arg2, arg, arg3);
      }
      t = t$3;
      i = (i + 1) | 0;
    }
  }
  if (t.w > 0) {
    const b2 = new Box(b.w, b.h, "inner");
    console.log(b2.toString());
  }
  return t.w;
}

/**
 * @template T
 * @param {Two<T>} t
 * @returns {Two<T>}
 */
function swapped(t) {
  /** @type {Two<T>} */
  const spread = t;
  return new Two(t.second, t.first);
}

/**
 * @param {Shape} x
 * @returns {Shape}
 */
function doubled(x) {
  /** @type {Shape} */
  let t$7;
  if (x instanceof Circle) {
    /** @type {Shape} */
    let t$4;
    {
      const spread = /** @type {Circle} */ (/** @type {unknown} */ (x));
      t$4 = new Circle(Math.imul(/** @type {Circle} */ (/** @type {unknown} */ (x)).r, 2));
    }
    t$7 = t$4;
  } else {
    /** @type {Square} */
    let t$6;
    if (x instanceof Square) {
      /** @type {Square} */
      let t$5;
      {
        const spread2 = /** @type {Square} */ (/** @type {unknown} */ (x));
        t$5 = new Square(Math.imul(/** @type {Square} */ (/** @type {unknown} */ (x)).side, 2));
      }
      t$6 = t$5;
    } else {
      t$6 = panic();
    }
    t$7 = t$6;
  }
  const made = t$7;
  return made;
}

/**
 * @param {Shape} x
 * @returns {number}
 */
function size(x) {
  const n = x instanceof Circle ? /** @type {Circle} */ (/** @type {unknown} */ (x)).r : x instanceof Square ? /** @type {Square} */ (/** @type {unknown} */ (x)).side : panic();
  return n;
}

/**
 * @param {boolean} c
 * @returns {Box}
 */
function picked(c) {
  if (c) {
    return new Box(9, a.h, a.label);
  } else {
    return a;
  }
}

/**
 * @param {(arg0: number) => Box} f
 * @returns {Box}
 */
function applied(f) {
  return f(4);
}

/** @returns {number} */
function moved() {
  u = new Box(7, 7);
  return 0;
}

/**
 * @param {Box | null} maybe
 * @param {unknown} any
 * @returns {number}
 */
function checked(maybe, any) {
  let n = 0;
  if (maybe != null) {
    const t$9 = n;
    /** @type {Box} */
    let t$8;
    {
      const spread = maybe;
      t$8 = new Box(1, spread.h, spread.label);
    }
    n = (t$9 + t$8.h) | 0;
  }
  if (any instanceof Box) {
    const t$11 = n;
    /** @type {Box} */
    let t$10;
    {
      const spread = /** @type {Box} */ (/** @type {unknown} */ (any));
      t$10 = new Box(spread.w, 2, spread.label);
    }
    n = (t$11 + t$10.w) | 0;
  }
  return n;
}

/**
 * @param {number} n
 * @returns {number}
 */
function positive(n) {
  if (n < 0) {
    bubble();
  }
  return n;
}

/**
 * @param {Box} b
 * @param {number} n
 * @returns {Box}
 */
function sized(b, n) {
  return new Box(positive(n), b.h, b.label);
}

/**
 * @param {boolean} c
 * @param {Box} b
 * @returns {number}
 */
function jumped(c, b) {
  /** @type {Box} */
  let x;
  if (c) {
    x = b;
  } else {
    return 0;
  }
  const y = new Box(5, x.h, x.label);
  /** @type {Box} */
  let t$12;
  {
    /** @type {Box} */
    let spread;
    if (c) {
      spread = b;
    } else {
      return 1;
    }
    t$12 = new Box(spread.w, 6, spread.label);
  }
  const z = t$12;
  return (y.area() + z.area()) | 0;
}

/**
 * @param {number} n
 * @returns {number}
 */
function looped(n) {
  let sum = 0;
  let i = 0;
  while (i < n) {
    /** @type {Box} */
    let x;
    if (i < 2) {
      x = a;
    } else {
      break;
    }
    /** @type {Box} */
    let t$13;
    {
      /** @type {Box} */
      let spread;
      if (i < 2) {
        spread = a;
      } else {
        break;
      }
      t$13 = new Box(spread.w, i, spread.label);
    }
    const y = t$13;
    sum = (sum + ((new Box(i, x.h, x.label).area() + y.area()) | 0)) | 0;
    i = (i + 1) | 0;
  }
  return sum;
}

/**
 * @param {Box} b
 * @param {number} n
 * @returns {number}
 */
function rescued(b, n) {
  /** @type {Box} */
  let x;
  /** @type {Box | null} */
  let held = null;
  try {
    held = sized(b, n);
  } catch {
  }
  if (held == null) {
    return 0;
  } else {
    x = held;
  }
  return new Box(x.w, 2, x.label).area();
}

class Sized extends /* @__PURE__ */ type() {
  /** @type {() => number} */
  area = /** @type {any} */ (undefined);
}

class Box extends /* @__PURE__ */ type(Sized) {
  /** @type {number} */
  #w;
  /** @type {number} */
  #h;
  /** @type {string | null} */
  #label;

  /**
   * @param {{ w: number, h: number, label?: string | null }} props
   * @returns {Box}
   */
  static new(props) {
    return new Box(props.w, props.h, props.label);
  }

  /**
   * @param {{ w?: number, h?: number, label?: string | null }} changes
   * @returns {Box}
   */
  with(changes) {
    return new Box(changes.w === undefined ? this.w : changes.w, changes.h === undefined ? this.h : changes.h, changes.label === undefined ? this.label : changes.label);
  }

  /**
   * @param {number} w
   * @param {number} h
   * @param {string | null} [label]
   */
  constructor(w, h, label) {
    super();
    label ??= null;
    this.#w = w;
    this.#h = h;
    this.#label = label;
  }

  /** @returns {number} */
  get w() {
    return this.#w;
  }

  /** @returns {number} */
  get h() {
    return this.#h;
  }

  /** @returns {string | null} */
  get label() {
    return this.#label;
  }

  /** @returns {number} */
  area() {
    return Math.imul(this.#w, this.#h);
  }

  /** @returns {string} */
  toString() {
    return `${this.#label ?? "box"} ${this.#w}x${this.#h}`;
  }
}

/** @template T */
class Two extends /* @__PURE__ */ type() {
  /** @type {T} */
  #first;
  /** @type {T} */
  #second;

  /**
   * @template T
   * @param {{ first: T, second: T }} props
   * @returns {Two<T>}
   */
  static new(props) {
    return new Two(props.first, props.second);
  }

  /**
   * @param {{ first?: T, second?: T }} changes
   * @returns {Two<T>}
   */
  with(changes) {
    return new Two(changes.first === undefined ? this.first : changes.first, changes.second === undefined ? this.second : changes.second);
  }

  /**
   * @param {T} first
   * @param {T} second
   */
  constructor(first, second) {
    super();
    this.#first = first;
    this.#second = second;
  }

  /** @returns {T} */
  get first() {
    return this.#first;
  }

  /** @returns {T} */
  get second() {
    return this.#second;
  }
}

class Step extends /* @__PURE__ */ type() {
  /** @type {number} */
  #n;
  /** @type {string} */
  #tag;

  /**
   * @param {{ n: number, tag: string }} props
   * @returns {Step}
   */
  static new(props) {
    return new Step(props.n, props.tag);
  }

  /**
   * @param {{ n?: number, tag?: string }} changes
   * @returns {Step}
   */
  with(changes) {
    return new Step(changes.n === undefined ? this.n : changes.n, changes.tag === undefined ? this.tag : changes.tag);
  }

  /**
   * @param {number} n
   * @param {string} tag
   */
  constructor(n, tag) {
    super();
    this.#n = n;
    this.#tag = tag;
  }

  /** @returns {number} */
  get n() {
    return this.#n;
  }

  /** @returns {string} */
  get tag() {
    return this.#tag;
  }

  /** @returns {Step} */
  next() {
    return new Step((this.#n + 1) | 0, this.#tag);
  }
}

class Shape extends /* @__PURE__ */ type() {}

class Circle extends /* @__PURE__ */ type(Shape) {
  /** @type {number} */
  #r;

  /** @param {number} r */
  constructor(r) {
    super();
    this.#r = r;
  }

  /** @returns {number} */
  get r() {
    return this.#r;
  }
}

class Square extends /* @__PURE__ */ type(Shape) {
  /** @type {number} */
  #side;

  /** @param {number} side */
  constructor(side) {
    super();
    this.#side = side;
  }

  /** @returns {number} */
  get side() {
    return this.#side;
  }
}

class Dial extends /* @__PURE__ */ type() {
  /** @type {number} */
  #level;
  /** @type {string | null} */
  #note;
  /** @type {number} */
  #twice;

  /**
   * @param {{ level?: number | null, note?: string | null, twice?: number | null }} props
   * @returns {Dial}
   */
  static new(props) {
    return new Dial(props.level, props.note, props.twice);
  }

  /**
   * @param {{ level?: number | null, note?: string | null, twice?: number | null }} changes
   * @returns {Dial}
   */
  with(changes) {
    return new Dial(changes.level === undefined ? this.level : changes.level, changes.note === undefined ? this.note : changes.note, changes.twice === undefined ? this.twice : changes.twice);
  }

  /**
   * @param {number | null} [level]
   * @param {string | null} [note]
   * @param {number | null} [twice]
   */
  constructor(level, note, twice) {
    super();
    level ??= 5;
    note ??= "n";
    twice ??= Math.imul(level, 2);
    this.#level = level;
    this.#note = note;
    this.#twice = twice;
  }

  /** @returns {number} */
  get level() {
    return this.#level;
  }

  /** @param {number} value */
  set level(value) {
    this.#level = value;
  }

  /** @returns {string | null} */
  get note() {
    return this.#note;
  }

  /** @returns {number} */
  get twice() {
    return this.#twice;
  }
}

class Mark extends /* @__PURE__ */ type() {
  /** @type {string | null} */
  #note;
  /** @type {number} */
  #size;

  /**
   * @param {{ note?: string | null, size?: number | null }} props
   * @returns {Mark}
   */
  static new(props) {
    return new Mark(props.note, props.size);
  }

  /**
   * @param {{ note?: string | null, size?: number | null }} changes
   * @returns {Mark}
   */
  with(changes) {
    return new Mark(changes.note === undefined ? this.note : changes.note, changes.size === undefined ? this.size : changes.size);
  }

  /**
   * @param {string | null} [note]
   * @param {number | null} [size]
   */
  constructor(note, size) {
    super();
    note ??= "n";
    size ??= 2;
    this.#note = note;
    this.#size = size;
  }

  /** @returns {string | null} */
  get note() {
    return this.#note;
  }

  /** @returns {number} */
  get size() {
    return this.#size;
  }
}

class Counted extends /* @__PURE__ */ type() {
  /** @type {number} */
  #n;
  /** @type {string} */
  #tag;

  /** @returns {number} */
  static get zero() {
    return Counted$zero;
  }

  /** @returns {string} */
  static get label() {
    return Counted$label;
  }

  /**
   * @param {{ n: number, tag: string }} props
   * @returns {Counted}
   */
  static new(props) {
    return new Counted(props.n, props.tag);
  }

  /**
   * @param {{ n?: number, tag?: string }} changes
   * @returns {Counted}
   */
  with(changes) {
    return new Counted(changes.n === undefined ? this.n : changes.n, changes.tag === undefined ? this.tag : changes.tag);
  }

  /**
   * @param {number} n
   * @param {string} tag
   */
  constructor(n, tag) {
    super();
    this.#n = n;
    this.#tag = tag;
  }

  /** @returns {number} */
  get n() {
    return this.#n;
  }

  /** @returns {string} */
  get tag() {
    return this.#tag;
  }

  /** @returns {Counted} */
  static one() {
    return new Counted(1, Counted.label);
  }
}

const a = /* @__PURE__ */ new Box(2, 3);
const b = grown(a);
console.log(`${a.toString()} ${b.toString()} ${areaOf(b)}`);
console.log(new Box(b.w, b.h, "named").toString());
const wide = a.w > 1 && new Box(10, a.h, a.label).area() > 20;
/** @type {Two<number>} */
const p = /* @__PURE__ */ new Two(1, 2);
/** @type {Two<number>} */
const q = /* @__PURE__ */ new Two(p.first, 5);
console.log(`${wide} ${q.first} ${q.second}`);
/** @type {Box} */
let t$14;
{
  const spread = new Box(7, a.h, a.label);
  t$14 = new Box(spread.w, 8, spread.label);
}
const nested = t$14;
console.log(both(said("one", 1), new Box(a.w, said("two", 2), a.label)));
console.log(`${nested.toString()} ${a.w > 5 || new Box(said("three", 3), a.h, a.label).w === 3}`);
console.log(widths(a, 3).toString());
const s = new Step(1, "s").next().next();
/** @type {Two<number>} */
const same = /* @__PURE__ */ new Two(q.first, q.second);
/** @type {Two<string>} */
const words = /* @__PURE__ */ new Two("a", "b");
/** @type {Two<string>} */
const flipped = swapped(words);
console.log(`${s.n} ${s.tag} ${same.first}${same.second} ${flipped.first}${flipped.second}`);
console.log(`${size(doubled(new Circle(3)))} ${size(doubled(new Square(5)))}`);
const made = applied((n) => new Box(a.w, n, a.label));
console.log(`${picked(true).toString()} ${picked(false).toString()} ${made.toString()}`);
const dial = /* @__PURE__ */ new Dial(1, null);
dial.level = 4;
const turned = /* @__PURE__ */ new Dial(dial.level, "m", dial.twice);
const mark = /* @__PURE__ */ new Mark(null);
const bigger = /* @__PURE__ */ new Mark(mark.note, 3);
console.log(`${turned.level} ${turned.note ?? "-"} ${turned.twice} ${bigger.note ?? "-"} ${bigger.size}`);
/** @type {number} */
const Counted$zero = 0;
/** @type {string} */
const Counted$label = "c";
/** @type {Counted} */
let t$15;
{
  const spread2 = Counted.one();
  t$15 = new Counted(Counted.zero, spread2.tag);
}
const counted = t$15;
console.log(`${counted.n} ${counted.tag} ${Counted.label} ${Counted.one().n}`);
let u = /* @__PURE__ */ new Box(1, 1);
/** @type {Box} */
let t$16;
{
  const spread3 = u;
  t$16 = new Box(moved(), spread3.h, spread3.label);
}
const kept = t$16;
console.log(`${kept.toString()} ${u.toString()} ${checked(a, b)}`);
/** @type {number} */
let t$17;
try {
  t$17 = positive(-1);
} catch {
  t$17 = 0;
}
const t$19 = t$17;
/** @type {number} */
let t$18;
try {
  t$18 = positive(5);
} catch {
  t$18 = -1;
}
const caught = new Box(t$19, t$18, a.label);
/** @type {string} */
let t$20;
try {
  t$20 = sized(a, 4).toString();
} catch {
  t$20 = "-";
}
console.log(`${caught.toString()} ${t$20}`);
/** @type {string} */
let t$21;
try {
  sized(a, -1);
  t$21 = "sized";
} catch {
  t$21 = "bubbled";
}
console.log(t$21);
console.log(`${jumped(true, a)} ${jumped(false, a)} ${looped(5)}`);
console.log(`${rescued(a, 4)} ${rescued(a, -1)}`);
/** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
const gate = new PromiseBuilder();

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn2(doAwait) {
  /** @type {Box} */
  let t$22;
  {
    const arg = a.w;
    /** @type {number} */
    let arg2;
    try {
      arg2 = yield doAwait(gate.promise);
    } catch {
      arg2 = -1;
    }
    t$22 = new Box(arg, arg2, "later");
  }
  const later = t$22;
  console.log(later.toString());
}

runAsync(adaptAwaiter(fn2));
gate.complete(6);
