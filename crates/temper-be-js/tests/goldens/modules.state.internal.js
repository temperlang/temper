import { type } from "@temperlang/core";

export class State extends /* @__PURE__ */ type() {
  /** @type {number} */
  #id;

  /** @param {number} id */
  constructor(id) {
    super();
    this.#id = id;
  }

  /** @returns {number} */
  get id() {
    return this.#id;
  }
}

export class Engine extends /* @__PURE__ */ type() {
  /** @type {number} */
  #n;

  /** @param {number} n */
  constructor(n) {
    super();
    this.#n = n;
  }

  /** @returns {number} */
  get n() {
    return this.#n;
  }
}

export class Parts extends /* @__PURE__ */ type() {
  /** @type {number} */
  #count;

  /** @param {number} count */
  constructor(count) {
    super();
    this.#count = count;
  }

  /** @returns {number} */
  get count() {
    return this.#count;
  }
}

export class Spot extends /* @__PURE__ */ type() {
  /** @type {number} */
  #x;
  /** @type {number} */
  #y;

  /**
   * @param {{ x: number, y: number }} props
   * @returns {Spot}
   */
  static new(props) {
    return new Spot(props.x, props.y);
  }

  /**
   * @param {{ x?: number, y?: number }} changes
   * @returns {Spot}
   */
  with(changes) {
    return new Spot(changes.x === undefined ? this.x : changes.x, changes.y === undefined ? this.y : changes.y);
  }

  /**
   * @param {number} x
   * @param {number} y
   */
  constructor(x, y) {
    super();
    this.#x = x;
    this.#y = y;
  }

  /** @returns {number} */
  get x() {
    return this.#x;
  }

  /** @returns {number} */
  get y() {
    return this.#y;
  }
}

export class Tag extends /* @__PURE__ */ type() {
  /** @type {string | null} */
  #name;
  /** @type {number} */
  #size;

  /**
   * @param {{ name: string | null, size?: number | null }} props
   * @returns {Tag}
   */
  static new(props) {
    return new Tag(props.name, props.size);
  }

  /**
   * @param {{ name?: string | null, size?: number | null }} changes
   * @returns {Tag}
   */
  with(changes) {
    return new Tag(changes.name === undefined ? this.name : changes.name, changes.size === undefined ? this.size : changes.size);
  }

  /**
   * @param {string | null} name
   * @param {number | null} [size]
   */
  constructor(name, size) {
    super();
    size ??= 1;
    this.#name = name;
    this.#size = size;
  }

  /** @returns {string | null} */
  get name() {
    return this.#name;
  }

  /** @returns {number} */
  get size() {
    return this.#size;
  }

  /**
   * @param {number} n
   * @returns {number}
   */
  with_(n) {
    return (this.#size + n) | 0;
  }
}

/** @template T */
export class Both extends /* @__PURE__ */ type() {
  /** @type {T} */
  #first;
  /** @type {T} */
  #second;

  /**
   * @template T
   * @param {{ first: T, second: T }} props
   * @returns {Both<T>}
   */
  static new(props) {
    return new Both(props.first, props.second);
  }

  /**
   * @param {{ first?: T, second?: T }} changes
   * @returns {Both<T>}
   */
  with(changes) {
    return new Both(changes.first === undefined ? this.first : changes.first, changes.second === undefined ? this.second : changes.second);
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

export const firstId = 1;
