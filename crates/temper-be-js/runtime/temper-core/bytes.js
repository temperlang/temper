// @ts-check

import { bubble, indexOutOfBounds, panic } from "./core.js";

const encoder = new TextEncoder();
const strictDecoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
const lossyDecoder = new TextDecoder("utf-8", { ignoreBOM: true });

/**
 * @param {number} length
 * @param {number} offset
 * @returns {never}
 */
const outOfSpan = (length, offset) => {
  if (offset < 0) {
    return indexOutOfBounds(offset, length);
  }
  return indexOutOfBounds(Math.max(offset, length), length);
};

/**
 * @param {number | bigint} value
 * @param {string} width
 * @returns {never}
 */
const outOfRange = (value, width) => panic(`value ${value} out of range for ${width}`);

/** @type {(bb: BytesBuilder, size: number) => number} */
let reserve;
/** @type {(bb: BytesBuilder, need: number) => void} */
let grow;
/** @type {(bb: BytesBuilder) => DataView} */
let viewOfBuilder;

export class BytesBuilder {
  #bytes = new Uint8Array(16);
  #view = new DataView(this.#bytes.buffer);
  #length = 0;

  get length() {
    return this.#length;
  }

  /** @param {Uint8Array} bytes */
  append(bytes) {
    const at = reserve(this, bytes.length);
    this.#bytes.set(bytes, at);
  }

  /** @param {string} text */
  appendUtf8(text) {
    grow(this, this.#length + text.length * 3);
    const { written } = encoder.encodeInto(text, this.#bytes.subarray(this.#length));
    this.#length += written;
  }

  /** @returns {Uint8Array} */
  toBytes() {
    return this.#bytes.slice(0, this.#length);
  }

  static {
    grow = (bb, need) => {
      if (need > bb.#bytes.length) {
        const grown = new Uint8Array(Math.max(need, bb.#bytes.length * 2));
        grown.set(bb.#bytes.subarray(0, bb.#length));
        bb.#bytes = grown;
        bb.#view = new DataView(grown.buffer);
      }
    };
    reserve = (bb, size) => {
      const at = bb.#length;
      grow(bb, at + size);
      bb.#length = at + size;
      return at;
    };
    viewOfBuilder = (bb) => bb.#view;
  }
}

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} size
 * @returns {DataView}
 */
const settable = (bb, offset, size) => {
  if ((offset >>> 0) + size > bb.length) {
    outOfSpan(bb.length, offset);
  }
  return viewOfBuilder(bb);
};

/**
 * @param {Uint8Array} b
 * @param {number} index
 * @returns {number}
 */
export const bytesGet = (b, index) => {
  if ((index >>> 0) >= b.length) {
    outOfSpan(b.length, index);
  }
  return b[index];
};

export const bytesGetU8 = bytesGet;

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @param {number} size
 */
const checkRead = (b, offset, size) => {
  if ((offset >>> 0) + size > b.length) {
    outOfSpan(b.length, offset);
  }
};

const scratch = new Uint8Array(8);
const scratchView = new DataView(scratch.buffer);

/**
 * The `size` bytes at `offset`, checked, copied to a view of their own.
 * @param {Uint8Array} b
 * @param {number} offset
 * @param {number} size
 * @returns {DataView}
 */
const loaded = (b, offset, size) => {
  checkRead(b, offset, size);
  for (let i = 0; i < size; ++i) {
    scratch[i] = b[offset + i];
  }
  return scratchView;
};

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {number}
 */
export const bytesGetI8 = (b, offset) => (bytesGet(b, offset) << 24) >> 24;

/**
 * @param {Uint8Array} b
 * @param {number} begin
 * @param {number} end
 * @returns {Uint8Array}
 */
export const bytesSlice = (b, begin, end) => {
  const length = b.length;
  return b.subarray(Math.min(Math.max(begin, 0), length), Math.min(Math.max(end, 0), length));
};

/**
 * @param {readonly Uint8Array[]} parts
 * @returns {Uint8Array}
 */
export const bytesConcat = (parts) => {
  let total = 0;
  for (const part of parts) {
    total += part.length;
  }
  const out = new Uint8Array(total);
  let at = 0;
  for (const part of parts) {
    out.set(part, at);
    at += part.length;
  }
  return out;
};

/**
 * @param {Uint8Array} b
 * @returns {Uint8Array}
 */
export const bytesCopy = (b) => new Uint8Array(b);

/**
 * @param {Uint8Array} b
 * @param {number} begin
 * @param {number} end
 * @returns {string}
 */
export const fromValidUtf8 = (b, begin, end) => lossyDecoder.decode(b.subarray(begin, end));

/**
 * @param {Uint8Array} a
 * @param {Uint8Array} b
 * @returns {boolean}
 */
export const bytesEq = (a, b) => {
  if (a.length !== b.length) {
    return false;
  }
  for (let i = 0; i < a.length; ++i) {
    if (a[i] !== b[i]) {
      return false;
    }
  }
  return true;
};

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {number}
 */
export const bytesGetU16Be = (b, offset) => {
  checkRead(b, offset, 2);
  return (b[offset] << 8) | b[offset + 1];
};

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {number}
 */
export const bytesGetU16Le = (b, offset) => {
  checkRead(b, offset, 2);
  return b[offset] | (b[offset + 1] << 8);
};

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {number}
 */
export const bytesGetI16Be = (b, offset) => (bytesGetU16Be(b, offset) << 16) >> 16;

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {number}
 */
export const bytesGetI16Le = (b, offset) => (bytesGetU16Le(b, offset) << 16) >> 16;

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {number}
 */
export const bytesGetI32Be = (b, offset) => {
  checkRead(b, offset, 4);
  return (b[offset] << 24) | (b[offset + 1] << 16) | (b[offset + 2] << 8) | b[offset + 3];
};

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {number}
 */
export const bytesGetI32Le = (b, offset) => {
  checkRead(b, offset, 4);
  return b[offset] | (b[offset + 1] << 8) | (b[offset + 2] << 16) | (b[offset + 3] << 24);
};

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {bigint}
 */
export const bytesGetU32Be = (b, offset) => BigInt(bytesGetI32Be(b, offset) >>> 0);

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {bigint}
 */
export const bytesGetU32Le = (b, offset) => BigInt(bytesGetI32Le(b, offset) >>> 0);

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {bigint}
 */
export const bytesGetI64Be = (b, offset) => loaded(b, offset, 8).getBigInt64(0, false);

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {bigint}
 */
export const bytesGetI64Le = (b, offset) => loaded(b, offset, 8).getBigInt64(0, true);

export const bytesGetU64BitsBe = bytesGetI64Be;
export const bytesGetU64BitsLe = bytesGetI64Le;

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {number}
 */
export const bytesGetF32Be = (b, offset) => loaded(b, offset, 4).getFloat32(0, false);

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {number}
 */
export const bytesGetF32Le = (b, offset) => loaded(b, offset, 4).getFloat32(0, true);

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {number}
 */
export const bytesGetF64Be = (b, offset) => loaded(b, offset, 8).getFloat64(0, false);

/**
 * @param {Uint8Array} b
 * @param {number} offset
 * @returns {number}
 */
export const bytesGetF64Le = (b, offset) => loaded(b, offset, 8).getFloat64(0, true);

/** @returns {BytesBuilder} */
export const bytesBuilderConstructor = () => new BytesBuilder();

/**
 * @param {BytesBuilder} bb
 * @param {Uint8Array} b
 */
export const bytesBuilderAppend = (bb, b) => bb.append(b);

/**
 * @param {BytesBuilder} bb
 * @param {string} text
 */
export const bytesBuilderAppendUtf8 = (bb, text) => bb.appendUtf8(text);

/**
 * @param {BytesBuilder} bb
 * @returns {Uint8Array}
 */
export const bytesBuilderToBytes = (bb) => bb.toBytes();

/**
 * @param {number} value
 * @param {number} min
 * @param {number} max
 * @param {string} width
 */
const checkValue = (value, min, max, width) => {
  if (value < min || value > max) {
    outOfRange(value, width);
  }
};

/**
 * @param {bigint} value
 */
const checkU32 = (value) => {
  if (value < 0n || value > 0xFFFFFFFFn) {
    outOfRange(value, "u32");
  }
};

/**
 * @param {DataView} view
 * @param {number} at
 * @param {number} value
 * @param {boolean} little
 */
const putF32 = (view, at, value, little) => {
  if (Number.isNaN(value)) {
    view.setUint32(at, 0x7FC00000, little);
  } else {
    view.setFloat32(at, value, little);
  }
};

/**
 * @param {DataView} view
 * @param {number} at
 * @param {number} value
 * @param {boolean} little
 */
const putF64 = (view, at, value, little) => {
  if (Number.isNaN(value)) {
    view.setBigUint64(at, 0x7FF8000000000000n, little);
  } else {
    view.setFloat64(at, value, little);
  }
};

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendU8 = (bb, value) => {
  checkValue(value, 0, 0xFF, "u8");
  const at = reserve(bb, 1);
  viewOfBuilder(bb).setUint8(at, value);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendI8 = (bb, value) => {
  checkValue(value, -0x80, 0x7F, "i8");
  const at = reserve(bb, 1);
  viewOfBuilder(bb).setInt8(at, value);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendU16Be = (bb, value) => {
  checkValue(value, 0, 0xFFFF, "u16");
  const at = reserve(bb, 2);
  viewOfBuilder(bb).setUint16(at, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendU16Le = (bb, value) => {
  checkValue(value, 0, 0xFFFF, "u16");
  const at = reserve(bb, 2);
  viewOfBuilder(bb).setUint16(at, value, true);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendI16Be = (bb, value) => {
  checkValue(value, -0x8000, 0x7FFF, "i16");
  const at = reserve(bb, 2);
  viewOfBuilder(bb).setInt16(at, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendI16Le = (bb, value) => {
  checkValue(value, -0x8000, 0x7FFF, "i16");
  const at = reserve(bb, 2);
  viewOfBuilder(bb).setInt16(at, value, true);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendI32Be = (bb, value) => {
  const at = reserve(bb, 4);
  viewOfBuilder(bb).setInt32(at, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendI32Le = (bb, value) => {
  const at = reserve(bb, 4);
  viewOfBuilder(bb).setInt32(at, value, true);
};

/**
 * @param {BytesBuilder} bb
 * @param {bigint} value
 */
export const bytesBuilderAppendU32Be = (bb, value) => {
  checkU32(value);
  const at = reserve(bb, 4);
  viewOfBuilder(bb).setUint32(at, Number(value), false);
};

/**
 * @param {BytesBuilder} bb
 * @param {bigint} value
 */
export const bytesBuilderAppendU32Le = (bb, value) => {
  checkU32(value);
  const at = reserve(bb, 4);
  viewOfBuilder(bb).setUint32(at, Number(value), true);
};

/**
 * @param {BytesBuilder} bb
 * @param {bigint} value
 */
export const bytesBuilderAppendI64Be = (bb, value) => {
  const at = reserve(bb, 8);
  viewOfBuilder(bb).setBigInt64(at, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {bigint} value
 */
export const bytesBuilderAppendI64Le = (bb, value) => {
  const at = reserve(bb, 8);
  viewOfBuilder(bb).setBigInt64(at, value, true);
};

export const bytesBuilderAppendU64BitsBe = bytesBuilderAppendI64Be;
export const bytesBuilderAppendU64BitsLe = bytesBuilderAppendI64Le;

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendF32Be = (bb, value) => {
  const at = reserve(bb, 4);
  putF32(viewOfBuilder(bb), at, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendF32Le = (bb, value) => {
  const at = reserve(bb, 4);
  putF32(viewOfBuilder(bb), at, value, true);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendF64Be = (bb, value) => {
  const at = reserve(bb, 8);
  putF64(viewOfBuilder(bb), at, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} value
 */
export const bytesBuilderAppendF64Le = (bb, value) => {
  const at = reserve(bb, 8);
  putF64(viewOfBuilder(bb), at, value, true);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetU8 = (bb, offset, value) => {
  const view = settable(bb, offset, 1);
  checkValue(value, 0, 0xFF, "u8");
  view.setUint8(offset, value);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetI8 = (bb, offset, value) => {
  const view = settable(bb, offset, 1);
  checkValue(value, -0x80, 0x7F, "i8");
  view.setInt8(offset, value);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetU16Be = (bb, offset, value) => {
  const view = settable(bb, offset, 2);
  checkValue(value, 0, 0xFFFF, "u16");
  view.setUint16(offset, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetU16Le = (bb, offset, value) => {
  const view = settable(bb, offset, 2);
  checkValue(value, 0, 0xFFFF, "u16");
  view.setUint16(offset, value, true);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetI16Be = (bb, offset, value) => {
  const view = settable(bb, offset, 2);
  checkValue(value, -0x8000, 0x7FFF, "i16");
  view.setInt16(offset, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetI16Le = (bb, offset, value) => {
  const view = settable(bb, offset, 2);
  checkValue(value, -0x8000, 0x7FFF, "i16");
  view.setInt16(offset, value, true);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetI32Be = (bb, offset, value) => {
  settable(bb, offset, 4).setInt32(offset, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetI32Le = (bb, offset, value) => {
  settable(bb, offset, 4).setInt32(offset, value, true);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {bigint} value
 */
export const bytesBuilderSetU32Be = (bb, offset, value) => {
  const view = settable(bb, offset, 4);
  checkU32(value);
  view.setUint32(offset, Number(value), false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {bigint} value
 */
export const bytesBuilderSetU32Le = (bb, offset, value) => {
  const view = settable(bb, offset, 4);
  checkU32(value);
  view.setUint32(offset, Number(value), true);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {bigint} value
 */
export const bytesBuilderSetI64Be = (bb, offset, value) => {
  settable(bb, offset, 8).setBigInt64(offset, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {bigint} value
 */
export const bytesBuilderSetI64Le = (bb, offset, value) => {
  settable(bb, offset, 8).setBigInt64(offset, value, true);
};

export const bytesBuilderSetU64BitsBe = bytesBuilderSetI64Be;
export const bytesBuilderSetU64BitsLe = bytesBuilderSetI64Le;

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetF32Be = (bb, offset, value) => {
  putF32(settable(bb, offset, 4), offset, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetF32Le = (bb, offset, value) => {
  putF32(settable(bb, offset, 4), offset, value, true);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetF64Be = (bb, offset, value) => {
  putF64(settable(bb, offset, 8), offset, value, false);
};

/**
 * @param {BytesBuilder} bb
 * @param {number} offset
 * @param {number} value
 */
export const bytesBuilderSetF64Le = (bb, offset, value) => {
  putF64(settable(bb, offset, 8), offset, value, true);
};

/**
 * @param {string} s
 * @returns {Uint8Array}
 */
export const stringToUtf8 = (s) => encoder.encode(s);

/**
 * @param {Uint8Array} b
 * @returns {string}
 */
export const stringFromUtf8 = (b) => {
  try {
    return strictDecoder.decode(b);
  } catch {
    return bubble();
  }
};

/**
 * @param {Uint8Array} b
 * @returns {string}
 */
export const stringFromUtf8Lossy = (b) => lossyDecoder.decode(b);
