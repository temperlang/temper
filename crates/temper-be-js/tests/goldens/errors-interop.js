import {
  divIntInt,
  errorCause,
  listedGet,
  namedErrors,
  panic,
  withCause,
} from "@temperlang/core";

/**
 * @param {string} key
 * @returns {number}
 * @throws {NotFound}
 */
export function lookup(key) {
  if (key === "a") {
    return 1;
  }
  throw new NotFound(key);
}

/**
 * @param {string} text
 * @returns {number}
 * @throws {SignError}
 */
export function sign(text) {
  {
    if (text === "+") {
      return 1;
    } else if (text === "-") {
      return -1;
    } else if (text === "") {
      throw new EmptyText();
    } else {
      throw new BadSign(text);
    }
  }
}

/**
 * @param {string} name
 * @returns {number}
 * @throws {LookupFailed}
 */
export function setting(name) {
  try {
    return lookup(name);
  } catch (failure) {
    if (!(failure instanceof NotFound)) throw failure;
    throw withCause(new LookupFailed(name), failure);
  }
}

/**
 * @param {string} name
 * @returns {number}
 * @throws {LookupFailed}
 */
export function madeBefore(name) {
  const failure = new LookupFailed(name);
  try {
    return lookup(name);
  } catch (e$) {
    if (!(e$ instanceof NotFound)) throw e$;
    throw failure;
  }
}

/**
 * @param {string} name
 * @returns {number}
 * @throws {LookupFailed}
 */
export function thrownAgain(name) {
  try {
    return setting(name);
  } catch (e) {
    if (!(e instanceof LookupFailed)) throw e;
    /** @type {number} */
    let t$0;
    try {
      t$0 = lookup("q");
    } catch (e$) {
      if (!(e$ instanceof NotFound)) throw e$;
      throw e;
    }
    return t$0;
  }
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {NotFound}
 */
export function risky(n) {
  if (n > 1) {
    panic();
  }
  return lookup("a");
}

/**
 * @param {string} name
 * @returns {string}
 */
export function explained(name) {
  try {
    return setting(name).toString();
  } catch (e) {
    if (!(e instanceof LookupFailed)) throw e;
    const cause = errorCause(e);
    const why = cause != null ? cause.message : "nothing";
    return `${e.message} for ${e.name_}, from ${why}`;
  }
}

/**
 * @param {string} text
 * @returns {string}
 */
export function signMessage(text) {
  try {
    return sign(text).toString();
  } catch (e) {
    if (!(e instanceof SignError)) throw e;
    return e.message;
  }
}

/**
 * @param {string} name
 * @returns {string}
 */
export function earlyCause(name) {
  try {
    return madeBefore(name).toString();
  } catch (e) {
    if (!(e instanceof LookupFailed)) throw e;
    const cause = errorCause(e);
    return cause != null ? cause.message : "nothing";
  }
}

/**
 * @param {SignError} e
 * @returns {string}
 */
export function signName(e) {
  {
    if (e instanceof BadSign) {
      return "bad sign";
    } else if (e instanceof EmptyText) {
      return "empty text";
    } else {
      panic();
    }
  }
}

/**
 * @param {string} key
 * @param {string} text
 * @returns {number}
 */
export function mixed(key, text) {
  try {
    return (lookup(key) + divIntInt(10, sign(text))) | 0;
  } catch (e$) {
    if (!(e$ instanceof ErrorsInteropError)) throw e$;
    return -1;
  }
}

/**
 * @param {readonly string[]} texts
 * @returns {string}
 */
export function firstSign(texts) {
  {
    const length = texts.length;
    let i = 0;
    while (i < length) {
      const t = listedGet(/** @type {string[]} */ (texts), i);
      i = (i + 1) | 0;
      /** @type {number} */
      let s;
      /** @type {SignError | null} */
      let caught = null;
      /** @type {number | null} */
      let held = null;
      try {
        held = sign(t);
      } catch (failure) {
        if (!(failure instanceof SignError)) throw failure;
        caught = failure;
      }
      if (held == null) {
        const e = /** @type {SignError} */ (caught);
        if (e instanceof BadSign) {
          return `bad ${/** @type {BadSign} */ (e).text}`;
        }
        continue;
      } else {
        s = held;
      }
      return s.toString();
    }
  }
  return "none";
}

/**
 * @param {readonly string[]} keys
 * @returns {string}
 */
export function firstMissing(keys) {
  {
    const length = keys.length;
    let i = 0;
    while (i < length) {
      const k = listedGet(/** @type {string[]} */ (keys), i);
      i = (i + 1) | 0;
      /** @type {number} */
      let n;
      /** @type {NotFound | null} */
      let caught = null;
      /** @type {number | null} */
      let held = null;
      try {
        held = lookup(k);
      } catch (failure) {
        if (!(failure instanceof NotFound)) throw failure;
        caught = failure;
      }
      if (held == null) {
        const e = /** @type {NotFound} */ (caught);
        return e.key;
      } else {
        n = held;
      }
      if (n < 0) {
        break;
      }
    }
  }
  return "none";
}

export class ErrorsInteropError extends Error {}

namedErrors(ErrorsInteropError);

export class NotFound extends ErrorsInteropError {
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

export class SignError extends ErrorsInteropError {}

export class BadSign extends SignError {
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
  toString() {
    return `BadSign(${this.#text})`;
  }

  /** @returns {string} */
  get message() {
    return `bad sign (text: ${this.#text})`;
  }
}

export class EmptyText extends SignError {
  /** @returns {string} */
  get message() {
    return "no text";
  }

  /** @returns {string} */
  toString() {
    return "EmptyText()";
  }
}

export class LookupFailed extends ErrorsInteropError {
  /** @type {string} */
  #name_;

  /** @param {string} name */
  constructor(name) {
    super();
    this.#name_ = name;
  }

  /** @returns {string} */
  get name_() {
    return this.#name_;
  }

  /** @returns {string} */
  get message() {
    return `lookup failed (name: ${this.#name_})`;
  }
}

console.log(`${lookup("a")} ${sign("-")} ${setting("a")}`);
console.log(`${mixed("a", "")} ${mixed("z", "+")} ${mixed("a", "-")}`);
console.log(`${explained("port")}; ${explained("a")}; ${signMessage("x")}`);
console.log(`${earlyCause("soon")}; ${firstMissing(Object.freeze(["a", "b", "c"]))} ${firstMissing(Object.freeze(["a"]))}`);
console.log(`${firstSign(Object.freeze(["", "+"]))} ${firstSign(Object.freeze(["", "?"]))} ${firstSign(Object.freeze([]))}`);
