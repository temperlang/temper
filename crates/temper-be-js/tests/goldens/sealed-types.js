import { listedGet, panic, type } from "@temperlang/core";

/**
 * @param {Expr} e
 * @returns {string}
 */
export function show(e) {
  const shown = e instanceof Lit ? /** @type {Lit} */ (/** @type {unknown} */ (e)).text : e instanceof Add ? `(${show(/** @type {Add} */ (/** @type {unknown} */ (e)).left)} + ${show(/** @type {Add} */ (/** @type {unknown} */ (e)).right)})` : panic();
  return shown;
}

/**
 * @param {Lit} lit
 * @returns {string}
 */
export function litKind(lit) {
  const kind = lit instanceof Num ? "num" : lit instanceof Str ? "str" : panic();
  return kind;
}

/**
 * @template T
 * @param {Tree<T>} tree
 * @returns {number}
 */
export function leaves(tree) {
  const count = tree instanceof Leaf ? 1 : tree instanceof Fork ? (leaves(/** @type {Fork<T>} */ (/** @type {unknown} */ (tree)).left) + leaves(/** @type {Fork<T>} */ (/** @type {unknown} */ (tree)).right)) | 0 : 0;
  return count;
}

/** @returns {readonly Token[]} */
export function tokens() {
  return Object.freeze([new Word("a"), new Space(), new Word("b")]);
}

/** @returns {ColorEnum} */
export function colors() {
  return new ColorEnum(Object.freeze([new Red(), new Blue()]));
}

/**
 * @param {Expr} e
 * @returns {string}
 */
function kindOf(e) {
  if (e instanceof Lit) {
    return "lit";
  } else {
    return "other";
  }
}

export class Expr extends type() {}

export class Lit extends type(Expr) {
  /** @type {string} */
  text = /** @type {any} */ (undefined);
}

export class Num extends type(Lit) {
  /** @type {number} */
  #value;

  /** @param {number} value */
  constructor(value) {
    super();
    this.#value = value;
  }

  /** @returns {number} */
  get value() {
    return this.#value;
  }

  /** @returns {string} */
  get text() {
    return this.#value.toString();
  }
}

export class Str extends type(Lit) {
  /** @type {string} */
  #value;

  /** @param {string} value */
  constructor(value) {
    super();
    this.#value = value;
  }

  /** @returns {string} */
  get value() {
    return this.#value;
  }

  /** @returns {string} */
  get text() {
    return `'${this.#value}'`;
  }
}

export class Add extends type(Expr) {
  /** @type {Expr} */
  #left;
  /** @type {Expr} */
  #right;

  /**
   * @param {{ left: Expr, right: Expr }} props
   * @returns {Add}
   */
  static new(props) {
    return new Add(props.left, props.right);
  }

  /**
   * @param {Expr} left
   * @param {Expr} right
   */
  constructor(left, right) {
    super();
    this.#left = left;
    this.#right = right;
  }

  /** @returns {Expr} */
  get left() {
    return this.#left;
  }

  /** @returns {Expr} */
  get right() {
    return this.#right;
  }
}

/** @template T */
export class Tree extends type() {}

/** @template T */
export class Leaf extends type(Tree) {
  /** @type {T} */
  #value;

  /** @param {T} value */
  constructor(value) {
    super();
    this.#value = value;
  }

  /** @returns {T} */
  get value() {
    return this.#value;
  }
}

/** @template T */
export class Fork extends type(Tree) {
  /** @type {Tree<T>} */
  #left;
  /** @type {Tree<T>} */
  #right;

  /**
   * @template T
   * @param {{ left: Tree<T>, right: Tree<T> }} props
   * @returns {Fork<T>}
   */
  static new(props) {
    return new Fork(props.left, props.right);
  }

  /**
   * @param {Tree<T>} left
   * @param {Tree<T>} right
   */
  constructor(left, right) {
    super();
    this.#left = left;
    this.#right = right;
  }

  /** @returns {Tree<T>} */
  get left() {
    return this.#left;
  }

  /** @returns {Tree<T>} */
  get right() {
    return this.#right;
  }
}

export class Pin extends type(Tree) {
  /** @type {number} */
  #at;

  /** @param {number} at */
  constructor(at) {
    super();
    this.#at = at;
  }

  /** @returns {number} */
  get at() {
    return this.#at;
  }
}

export class Token extends type() {
  /** @type {string} */
  text = /** @type {any} */ (undefined);
}

export class Word extends type(Token) {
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
}

class Space extends type(Token) {
  /** @returns {string} */
  get text() {
    return " ";
  }
}

export class Color extends type() {
  /** @type {string} */
  name = /** @type {any} */ (undefined);
}

export class Red extends type(Color) {
  /** @returns {string} */
  get name() {
    return "red";
  }
}

export class Blue extends type(Color) {
  /** @returns {string} */
  get name() {
    return "blue";
  }
}

export class ColorEnum extends type() {
  /** @type {readonly Color[]} */
  #colors;

  /** @param {readonly Color[]} colors */
  constructor(colors) {
    super();
    this.#colors = colors;
  }

  /** @returns {readonly Color[]} */
  get colors() {
    return this.#colors;
  }
}

const sum = new Add(new Num(1), new Add(new Str("two"), new Num(3)));
console.log(show(sum));
console.log(`${litKind(new Num(4))} ${litKind(new Str("x"))}`);
console.log(`${kindOf(new Num(5))} ${kindOf(sum)}`);
/** @type {Fork<number>} */
const tree = new Fork(new Leaf(1), new Fork(new Pin(2), new Leaf(3)));
console.log(`leaves ${leaves(tree)}`);
let text = "";
{
  /** @type {readonly Token[]} */
  const list = tokens();
  const length = list.length;
  let i = 0;
  while (i < length) {
    const t = listedGet(/** @type {Token[]} */ (list), i);
    i = (i + 1) | 0;
    text = text + t.text;
  }
}
console.log(`tokens '${text}'`);
let names = "";
{
  /** @type {readonly Color[]} */
  const list2 = colors().colors;
  const length2 = list2.length;
  let i2 = 0;
  while (i2 < length2) {
    const c = listedGet(/** @type {Color[]} */ (list2), i2);
    i2 = (i2 + 1) | 0;
    names = `${names} ${c.name}`;
  }
}
console.log(`colors${names}`);
