import { mapConstructor, pairConstructor, type } from "@temperlang/core";

/**
 * @param {string} name
 * @returns {string}
 */
export function greet(name) {
  return `hello ${name}`;
}

export class Shape extends /* @__PURE__ */ type() {
  /** @type {() => number} */
  area = /** @type {any} */ (undefined);
}

export class Square extends /* @__PURE__ */ type(Shape) {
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

  /** @returns {number} */
  area() {
    return this.#side * this.#side;
  }
}

export class Circle extends /* @__PURE__ */ type(Shape) {
  /** @type {number} */
  #radius;

  /** @param {number} radius */
  constructor(radius) {
    super();
    this.#radius = radius;
  }

  /** @returns {number} */
  get radius() {
    return this.#radius;
  }

  /** @returns {number} */
  area() {
    return 3.0 * this.#radius * this.#radius;
  }
}

export class Unit extends /* @__PURE__ */ type() {
  /** @type {string} */
  #symbol;
  /** @type {number} */
  #scale;

  /** @returns {Unit} */
  static get metre() {
    return Unit$metre;
  }

  /** @returns {Unit} */
  static get foot() {
    return Unit$foot;
  }

  /** @returns {readonly Unit[]} */
  static get all() {
    return Unit$all;
  }

  /**
   * @param {{ symbol: string, scale: number }} props
   * @returns {Unit}
   */
  static new(props) {
    return new Unit(props.symbol, props.scale);
  }

  /**
   * @param {string} symbol
   * @param {number} scale
   */
  constructor(symbol, scale) {
    super();
    this.#symbol = symbol;
    this.#scale = scale;
  }

  /** @returns {string} */
  get symbol() {
    return this.#symbol;
  }

  /** @returns {number} */
  get scale() {
    return this.#scale;
  }
}

/** @type {Noisy} */
let Noisy$instance;

export class Noisy extends /* @__PURE__ */ type() {
  /** @type {string} */
  #name;

  /** @returns {Noisy} */
  static get instance() {
    return Noisy$instance;
  }

  /** @param {string} name */
  constructor(name) {
    super();
    console.log(`made ${name}`);
    this.#name = name;
  }

  /** @returns {string} */
  get name() {
    return this.#name;
  }
}

/** @type {Unit} */
const Unit$metre = /* @__PURE__ */ new Unit("m", 1.0);
/** @type {Unit} */
const Unit$foot = /* @__PURE__ */ new Unit("ft", 0.3048);
/** @type {readonly Unit[]} */
const Unit$all = /* @__PURE__ */ Object.freeze([Unit$metre, Unit$foot]);
export const unitSquare = /* @__PURE__ */ new Square(1.0);
/** @type {readonly string[]} */
export const symbols = /* @__PURE__ */ Object.freeze(["m", "ft"]);
/** @type {Map<string, number>} */
export const scales = /* @__PURE__ */ mapConstructor(/** @type {any} */ (/* @__PURE__ */ Object.freeze([/* @__PURE__ */ pairConstructor("m", 1.0), /* @__PURE__ */ pairConstructor("ft", 0.3048)])));
Noisy$instance = new Noisy("first");
console.log(greet("tree"));
