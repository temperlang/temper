import {
  bytesBuilderConstructor,
  bytesBuilderToBytes,
  bytesCopy,
  bytesGet,
  divIntInt,
  listedJoin,
  listedMap,
  stringFromUtf8,
  stringFromUtf8Lossy,
  type,
} from "@temperlang/core";

/**
 * @param {Uint8Array} b
 * @returns {string}
 */
function toHex(b) {
  const out = [""];
  {
    let i = 0;
    while (i < b.length) {
      const v = bytesGet(b, i);
      if (v < 16) {
        out[0] += "0";
      }
      const t$0 = v.toString(16);
      out[0] += t$0;
      i = (i + 1) | 0;
    }
  }
  return out[0];
}

/** @param {Uint8Array} data */
function keepInner(data) {
  kept = data;
}

/** @param {Uint8Array} data */
export function keep(data) {
  keepInner(bytesCopy(data));
}

/** @param {Uint8Array | null} data */
function keepMaybeInner(data) {
  if (data != null) {
    kept = data;
  }
}

/** @param {Uint8Array | null} data */
export function keepMaybe(data) {
  keepMaybeInner(data == null ? null : bytesCopy(data));
}

/** @returns {Uint8Array} */
function heldInner() {
  return kept;
}

/** @returns {Uint8Array} */
export function held() {
  return bytesCopy(heldInner());
}

/**
 * @param {boolean} present
 * @returns {Uint8Array | null}
 */
function heldIfInner(present) {
  if (present) {
    return kept;
  } else {
    return null;
  }
}

/**
 * @param {boolean} present
 * @returns {Uint8Array | null}
 */
export function heldIf(present) {
  const value = heldIfInner(present);
  return value == null ? null : bytesCopy(value);
}

/** @returns {string} */
export function heldHex() {
  return toHex(kept);
}

/**
 * @param {Uint8Array} data
 * @returns {Uint8Array}
 */
export function same(data) {
  return data;
}

/**
 * @param {Uint8Array} data
 * @returns {string}
 */
export function decoded(data) {
  /** @type {string} */
  let strict;
  try {
    strict = stringFromUtf8(data);
  } catch {
    strict = "invalid";
  }
  return `${strict} ${stringFromUtf8Lossy(data)}`;
}

/** @param {readonly Uint8Array[]} parts */
function keepAllInner(parts) {
  keptList = parts;
}

/** @param {readonly Uint8Array[]} parts */
export function keepAll(parts) {
  keepAllInner(listedMap(/** @type {Uint8Array[]} */ (parts), (element) => bytesCopy(element)));
}

/** @returns {string} */
export function keptAllHex() {
  return listedJoin(/** @type {Uint8Array[]} */ (keptList), ",", (b) => toHex(b));
}

/** @param {Sink} sink */
export function feed(sink) {
  sink.take(bytesCopy(kept));
}

/**
 * @param {number} one
 * @returns {number}
 */
function counted(one) {
  let n = 0;
  /** @returns {number} */
  function next() {
    n = (n + 1) | 0;
    return n;
  }
  const t$2 = n;
  /** @type {number} */
  let t$1;
  try {
    t$1 = divIntInt(next(), one);
  } catch {
    t$1 = 0;
  }
  return (t$2 + t$1) | 0;
}

/** @returns {number} */
function thrown() {
  let n = 0;
  /** @returns {number} */
  function next() {
    n = (n + 1) | 0;
    return n;
  }
  const t$4 = n;
  /** @type {number} */
  let t$3;
  try {
    t$3 = next();
  } catch {
    t$3 = 0;
  }
  return (t$4 + t$3) | 0;
}

export class Box extends type() {
  /** @type {Uint8Array} */
  #stored;

  /** @param {Uint8Array} data */
  constructor(data) {
    super();
    data = bytesCopy(data);
    this.#stored = data;
  }

  /** @returns {Uint8Array} */
  get bytesInner() {
    return this.#stored;
  }

  /** @returns {Uint8Array} */
  get bytes() {
    return bytesCopy(this.bytesInner);
  }

  /** @returns {string} */
  hex() {
    return toHex(this.#stored);
  }
}

export class Packet extends type() {
  /** @type {Uint8Array} */
  #payloadStored;

  /** @param {Uint8Array} payload */
  constructor(payload) {
    super();
    payload = bytesCopy(payload);
    this.#payloadStored = payload;
  }

  /** @returns {Uint8Array} */
  get payload() {
    return bytesCopy(this.#payloadStored);
  }
}

export class Sink extends type() {
  /** @type {(data: Uint8Array) => void} */
  take = /** @type {any} */ (undefined);
}

const bytes = Uint8Array.of(1, 2);
let kept = bytesBuilderToBytes(bytesBuilderConstructor());
/** @type {readonly Uint8Array[]} */
let keptList = Object.freeze([]);
keepInner(bytes);
const box = new Box(heldInner());
console.log(`${heldHex()} ${box.hex()} ${(heldIfInner(true) ?? box.bytesInner).length}`);
console.log(counted(1).toString());
console.log(thrown().toString());
