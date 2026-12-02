import {
  listBuilderToList,
  listedGet,
  stringCountBetween,
  stringToInt32,
  type,
} from "@temperlang/core";

/**
 * @param {string} s
 * @returns {number | null}
 */
function parse(s) {
  return stringToInt32(s, null);
}

/**
 * @param {string} a
 * @param {string} b
 * @returns {number | null}
 */
function sum(a, b) {
  /** @type {number} */
  let t$0;
  {
    /** @type {number} */
    let t;
    const subject = parse(a);
    if (subject == null) {
      return null;
    } else {
      t = subject;
    }
    t$0 = t;
  }
  const t$2 = t$0;
  /** @type {number} */
  let t$1;
  {
    /** @type {number} */
    let t2;
    const subject2 = parse(b);
    if (subject2 == null) {
      return null;
    } else {
      t2 = subject2;
    }
    t$1 = t2;
  }
  return (t$2 + t$1) | 0;
}

/**
 * @param {Box | null} box
 * @returns {string | null}
 */
function innerLabel(box) {
  /** @type {string} */
  let t$3;
  {
    /** @type {string} */
    let t;
    /** @type {string | null} */
    let t$4;
    {
      const subject2 = box == null ? null : box.inner;
      t$4 = subject2 == null ? null : subject2.label;
    }
    const subject = t$4;
    if (subject == null) {
      return null;
    } else {
      t = subject;
    }
    t$3 = t;
  }
  return `[${t$3}]`;
}

/**
 * @param {readonly string[]} texts
 * @returns {readonly number[] | null}
 */
function firstDigits(texts) {
  /** @type {number[]} */
  const out = [];
  {
    const length = texts.length;
    let i = 0;
    while (i < length) {
      const text = listedGet(/** @type {string[]} */ (texts), i);
      i = (i + 1) | 0;
      const t$6 = out;
      /** @type {number} */
      let t$5;
      {
        /** @type {number} */
        let t;
        const subject = parse(text);
        if (subject == null) {
          return null;
        } else {
          t = subject;
        }
        t$5 = t;
      }
      t$6.push(t$5);
    }
  }
  return listBuilderToList(out);
}

/**
 * @param {string} s
 * @param {(arg0: number | null) => number | null} f
 * @returns {string}
 */
function applied(s, f) {
  return (f(parse(s)) ?? -1).toString();
}

/**
 * @param {number | null} x
 * @returns {string}
 */
function show(x) {
  return (x == null ? -1 : x).toString();
}

/**
 * @param {number | null} x
 * @returns {number | null}
 */
function double(x) {
  /** @type {number} */
  let t$7;
  {
    /** @type {number} */
    let t;
    if (x == null) {
      return null;
    } else {
      t = x;
    }
    t$7 = t;
  }
  return Math.imul(t$7, 2);
}

class Box extends type() {
  /** @type {string} */
  #label;
  /** @type {Box | null} */
  #inner;

  /**
   * @param {{ label: string, inner: Box | null }} props
   * @returns {Box}
   */
  static new(props) {
    return new Box(props.label, props.inner);
  }

  /**
   * @param {string} label
   * @param {Box | null} inner
   */
  constructor(label, inner) {
    super();
    this.#label = label;
    this.#inner = inner;
  }

  /** @returns {string} */
  get label() {
    return this.#label;
  }

  /** @returns {Box | null} */
  get inner() {
    return this.#inner;
  }

  /** @returns {number | null} */
  get depth() {
    /** @type {Box} */
    let t$8;
    {
      /** @type {Box} */
      let t;
      const subject = this.#inner;
      if (subject == null) {
        return null;
      } else {
        t = subject;
      }
      t$8 = t;
    }
    return (t$8.labelLength() + 1) | 0;
  }

  /** @returns {number} */
  labelLength() {
    return stringCountBetween(this.#label, 0, this.#label.length);
  }
}

console.log(`sum: ${show(sum("1", "2"))} ${show(sum("1", "x"))} ${show(sum("y", "2"))}`);
const box = new Box("outer", new Box("in", null));
console.log(`inner: ${innerLabel(box) ?? "none"} ${innerLabel(box.inner) ?? "none"} ${innerLabel(null) ?? "none"}`);
console.log(`depth: ${show(box.depth)} ${show(new Box("leaf", null).depth)}`);
console.log(`digits: ${(firstDigits(Object.freeze(["1", "2"])) ?? Object.freeze([])).length} ${firstDigits(Object.freeze(["1", "z"])) == null}`);
console.log(`literal: ${applied("4", double)} ${applied("w", double)}`);
