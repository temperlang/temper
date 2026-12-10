import {
  bubble,
  bytesBuilderAppend,
  bytesBuilderAppendF32Be,
  bytesBuilderAppendF32Le,
  bytesBuilderAppendF64Be,
  bytesBuilderAppendI16Le,
  bytesBuilderAppendI32Be,
  bytesBuilderAppendI32Le,
  bytesBuilderAppendI64Le,
  bytesBuilderAppendI8,
  bytesBuilderAppendU16Be,
  bytesBuilderAppendU16Le,
  bytesBuilderAppendU32Be,
  bytesBuilderAppendU32Le,
  bytesBuilderAppendU64BitsBe,
  bytesBuilderAppendU64BitsLe,
  bytesBuilderAppendU8,
  bytesBuilderConstructor,
  bytesBuilderSetU8,
  bytesBuilderToBytes,
  bytesEq,
  bytesGet,
  bytesGetF32Be,
  bytesGetF32Le,
  bytesGetF64Be,
  bytesGetI16Le,
  bytesGetI32Be,
  bytesGetI32Le,
  bytesGetI64Le,
  bytesGetI8,
  bytesGetU16Be,
  bytesGetU16Le,
  bytesGetU32Be,
  bytesGetU32Le,
  bytesGetU64BitsLe,
  bytesGetU8,
  bytesSlice,
  clampInt64,
  cmpFloat64,
  eqFloat64,
  float64ToString,
  listBuilderToList,
  listedGet,
  listedMap,
  panic,
  type,
} from "@temperlang/core";

/**
 * @param {Uint8Array} b
 * @returns {string}
 */
function hex(b) {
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

/**
 * @param {readonly number[]} values
 * @returns {Uint8Array}
 */
function bytesOf(values) {
  const b = bytesBuilderConstructor();
  {
    const length = values.length;
    let i = 0;
    while (i < length) {
      const v = listedGet(/** @type {number[]} */ (values), i);
      i = (i + 1) | 0;
      bytesBuilderAppendU8(b, v);
    }
  }
  return bytesBuilderToBytes(b);
}

/**
 * @param {Uint8Array} b
 * @returns {string}
 */
function tryShape(b) {
  /** @type {Shape | null} */
  let decoded;
  try {
    decoded = Shape.decode(b, 0);
  } catch {
    decoded = null;
  }
  if (decoded == null) {
    return "failed";
  } else {
    return hex(decoded.encode());
  }
}

/**
 * @param {number} at
 * @param {number} value
 * @returns {Uint8Array}
 */
function changed(at, value) {
  const b = bytesBuilderConstructor();
  bytesBuilderAppend(b, shapeBytes);
  bytesBuilderSetU8(b, at, value);
  return bytesBuilderToBytes(b);
}

/**
 * @param {Ihdr} h
 * @returns {Uint8Array}
 */
function ihdrByHand(h) {
  const out = bytesBuilderConstructor();
  bytesBuilderAppendU32Be(out, h.width);
  bytesBuilderAppendU32Be(out, h.height);
  bytesBuilderAppendU8(out, h.bitDepth);
  bytesBuilderAppendU8(out, h.colorType);
  bytesBuilderAppendU8(out, h.compressionMethod);
  bytesBuilderAppendU8(out, h.filterMethod);
  bytesBuilderAppendU8(out, h.interlaceMethod);
  return bytesBuilderToBytes(out);
}

/**
 * @param {Uint8Array} b
 * @returns {boolean}
 */
function isWasm(b) {
  if (b.length >= WasmPreamble.byteSize) {
    /** @type {WasmPreamble} */
    let t$1;
    try {
      t$1 = WasmPreamble.decode(b, 0);
    } catch {
      t$1 = panic();
    }
    return bytesEq(t$1.magic, wasmMagic);
  } else {
    return false;
  }
}

/**
 * @param {number} at
 * @returns {string}
 */
function paddedChanged(at) {
  const b = bytesBuilderConstructor();
  bytesBuilderAppend(b, paddedBytes);
  bytesBuilderSetU8(b, at, 9);
  /** @type {Padded | null} */
  let decoded;
  try {
    decoded = Padded.decode(bytesBuilderToBytes(b), 0);
  } catch {
    decoded = null;
  }
  if (decoded == null) {
    return "failed";
  } else {
    return hex(decoded.encode());
  }
}

/** @type {number} */
let Ints$byteSize;

class Ints extends type() {
  /** @type {number} */
  #a;
  /** @type {number} */
  #b;
  /** @type {number} */
  #c;
  /** @type {number} */
  #d;
  /** @type {number} */
  #e;
  /** @type {number} */
  #f;
  /** @type {bigint} */
  #g;
  /** @type {bigint} */
  #h;

  /** @returns {number} */
  static get byteSize() {
    return Ints$byteSize;
  }

  /**
   * @param {{ a: number, b: number, c: number, d: number, e: number, f: number, g: bigint, h: bigint }} props
   * @returns {Ints}
   */
  static new(props) {
    return new Ints(props.a, props.b, props.c, props.d, props.e, props.f, props.g, props.h);
  }

  /**
   * @param {number} a
   * @param {number} b
   * @param {number} c
   * @param {number} d
   * @param {number} e
   * @param {number} f
   * @param {bigint} g
   * @param {bigint} h
   */
  constructor(a, b, c, d, e, f, g, h) {
    super();
    if (a < 0 || a > 255) {
      panic(`value ${a} out of range for u8`);
    }
    this.#a = a;
    if (b < -128 || b > 127) {
      panic(`value ${b} out of range for i8`);
    }
    this.#b = b;
    if (c < 0 || c > 65535) {
      panic(`value ${c} out of range for u16`);
    }
    this.#c = c;
    if (d < -32768 || d > 32767) {
      panic(`value ${d} out of range for i16`);
    }
    this.#d = d;
    this.#e = e;
    this.#f = f;
    if (g < 0n || g > 4294967295n) {
      panic(`value ${g.toString()} out of range for u32`);
    }
    this.#g = g;
    if (h < 0n || h > 4294967295n) {
      panic(`value ${h.toString()} out of range for u32`);
    }
    this.#h = h;
  }

  /** @returns {number} */
  get a() {
    return this.#a;
  }

  /** @returns {number} */
  get b() {
    return this.#b;
  }

  /** @returns {number} */
  get c() {
    return this.#c;
  }

  /** @returns {number} */
  get d() {
    return this.#d;
  }

  /** @returns {number} */
  get e() {
    return this.#e;
  }

  /** @returns {number} */
  get f() {
    return this.#f;
  }

  /** @returns {bigint} */
  get g() {
    return this.#g;
  }

  /** @returns {bigint} */
  get h() {
    return this.#h;
  }

  /**
   * @param {Ints} value
   * @param {import("@temperlang/core/bytes.js").BytesBuilder} out
   */
  static encodeTo(value, out) {
    bytesBuilderAppendU8(out, value.#a);
    bytesBuilderAppendI8(out, value.#b);
    bytesBuilderAppendU16Be(out, value.#c);
    bytesBuilderAppendI16Le(out, value.#d);
    bytesBuilderAppendI32Be(out, value.#e);
    bytesBuilderAppendI32Le(out, value.#f);
    bytesBuilderAppendU32Be(out, value.#g);
    bytesBuilderAppendU32Le(out, value.#h);
  }

  /**
   * @param {Uint8Array} bytes
   * @param {number} offset
   * @returns {Ints}
   */
  static decode(bytes, offset) {
    if (offset < 0) {
      panic(`index ${offset} out of bounds for length ${bytes.length}`);
    }
    if (((bytes.length - offset) | 0) < 22) {
      Ints.truncated();
    }
    const a2 = bytesGetU8(bytes, offset);
    const b2 = bytesGetI8(bytes, (offset + 1) | 0);
    const c2 = bytesGetU16Be(bytes, (offset + 2) | 0);
    const d2 = bytesGetI16Le(bytes, (offset + 4) | 0);
    const e2 = bytesGetI32Be(bytes, (offset + 6) | 0);
    const f2 = bytesGetI32Le(bytes, (offset + 10) | 0);
    const g2 = bytesGetU32Be(bytes, (offset + 14) | 0);
    const h2 = bytesGetU32Le(bytes, (offset + 18) | 0);
    return new Ints(a2, b2, c2, d2, e2, f2, g2, h2);
  }

  /**
   * @param {Uint8Array} bytes
   * @returns {Ints}
   */
  static decodeExact(bytes) {
    if (bytes.length > 22) {
      Ints.extraBytes();
    }
    return Ints.decode(bytes, 0);
  }

  /** @returns {Uint8Array} */
  encode() {
    const out = bytesBuilderConstructor();
    Ints.encodeTo(this, out);
    return bytesBuilderToBytes(out);
  }

  static truncated() {
    bubble();
  }

  static extraBytes() {
    bubble();
  }
}

/** @type {number} */
let Wide$byteSize;

class Wide extends type() {
  /** @type {bigint} */
  #a;
  /** @type {bigint} */
  #b;
  /** @type {number} */
  #c;
  /** @type {number} */
  #d;
  /** @type {readonly number[]} */
  #e;

  /** @returns {number} */
  static get byteSize() {
    return Wide$byteSize;
  }

  /**
   * @param {{ a: bigint, b: bigint, c: number, d: number, e: readonly number[] }} props
   * @returns {Wide}
   */
  static new(props) {
    return new Wide(props.a, props.b, props.c, props.d, props.e);
  }

  /**
   * @param {bigint} a
   * @param {bigint} b
   * @param {number} c
   * @param {number} d
   * @param {readonly number[]} e
   */
  constructor(a, b, c, d, e) {
    super();
    this.#a = a;
    this.#b = b;
    const rounded = Math.fround(c);
    if (cmpFloat64(rounded, 3.4028234663852886e38) > 0 && cmpFloat64(c, rounded) < 0) {
      panic(`value ${float64ToString(c)} out of range for f32`);
    }
    if (cmpFloat64(rounded, -3.4028234663852886e38) < 0 && cmpFloat64(c, rounded) > 0) {
      panic(`value ${float64ToString(c)} out of range for f32`);
    }
    this.#c = rounded;
    this.#d = d;
    if (e.length !== 2) {
      panic(`Wide.e needs length 2, not ${e.length}`);
    }
    {
      const length = e.length;
      let i = 0;
      while (i < length) {
        const e2_2 = listedGet(/** @type {number[]} */ (e), i);
        i = (i + 1) | 0;
        const rounded2 = Math.fround(e2_2);
        if (cmpFloat64(rounded2, 3.4028234663852886e38) > 0 && cmpFloat64(e2_2, rounded2) < 0) {
          panic(`value ${float64ToString(e2_2)} out of range for f32`);
        }
        if (cmpFloat64(rounded2, -3.4028234663852886e38) < 0 && cmpFloat64(e2_2, rounded2) > 0) {
          panic(`value ${float64ToString(e2_2)} out of range for f32`);
        }
      }
    }
    this.#e = listedMap(/** @type {number[]} */ (e), (e2) => Math.fround(e2));
  }

  /** @returns {bigint} */
  get a() {
    return this.#a;
  }

  /** @returns {bigint} */
  get b() {
    return this.#b;
  }

  /** @returns {number} */
  get c() {
    return this.#c;
  }

  /** @returns {number} */
  get d() {
    return this.#d;
  }

  /** @returns {readonly number[]} */
  get e() {
    return this.#e;
  }

  /**
   * @param {Wide} value
   * @param {import("@temperlang/core/bytes.js").BytesBuilder} out
   */
  static encodeTo(value, out) {
    bytesBuilderAppendI64Le(out, value.#a);
    bytesBuilderAppendU64BitsLe(out, value.#b);
    bytesBuilderAppendF32Le(out, value.#c);
    bytesBuilderAppendF64Be(out, value.#d);
    {
      /** @type {readonly number[]} */
      const list = value.#e;
      const length = list.length;
      let i = 0;
      while (i < length) {
        const e2 = listedGet(/** @type {number[]} */ (list), i);
        i = (i + 1) | 0;
        bytesBuilderAppendF32Be(out, e2);
      }
    }
  }

  /**
   * @param {Uint8Array} bytes
   * @param {number} offset
   * @returns {Wide}
   */
  static decode(bytes, offset) {
    if (offset < 0) {
      panic(`index ${offset} out of bounds for length ${bytes.length}`);
    }
    if (((bytes.length - offset) | 0) < 36) {
      Wide.truncated();
    }
    const a2 = bytesGetI64Le(bytes, offset);
    const b2 = bytesGetU64BitsLe(bytes, (offset + 8) | 0);
    const c2 = bytesGetF32Le(bytes, (offset + 16) | 0);
    const d2 = bytesGetF64Be(bytes, (offset + 20) | 0);
    /** @type {number[]} */
    const eBuilder = [];
    {
      let i2 = 0;
      while (i2 < 2) {
        const item = bytesGetF32Be(bytes, (((offset + 28) | 0) + Math.imul(i2, 4)) | 0);
        eBuilder.push(item);
        i2 = (i2 + 1) | 0;
      }
    }
    /** @type {readonly number[]} */
    const e2 = listBuilderToList(eBuilder);
    return new Wide(a2, b2, c2, d2, e2);
  }

  /**
   * @param {Uint8Array} bytes
   * @returns {Wide}
   */
  static decodeExact(bytes) {
    if (bytes.length > 36) {
      Wide.extraBytes();
    }
    return Wide.decode(bytes, 0);
  }

  /** @returns {Uint8Array} */
  encode() {
    const out = bytesBuilderConstructor();
    Wide.encodeTo(this, out);
    return bytesBuilderToBytes(out);
  }

  static truncated() {
    bubble();
  }

  static extraBytes() {
    bubble();
  }
}

/** @type {number} */
let Point$byteSize;

class Point extends type() {
  /** @type {number} */
  #x;
  /** @type {number} */
  #y;

  /** @returns {number} */
  static get byteSize() {
    return Point$byteSize;
  }

  /**
   * @param {{ x: number, y: number }} props
   * @returns {Point}
   */
  static new(props) {
    return new Point(props.x, props.y);
  }

  /**
   * @param {number} x
   * @param {number} y
   */
  constructor(x, y) {
    super();
    if (x < -32768 || x > 32767) {
      panic(`value ${x} out of range for i16`);
    }
    this.#x = x;
    if (y < -32768 || y > 32767) {
      panic(`value ${y} out of range for i16`);
    }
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

  /**
   * @param {Point} value
   * @param {import("@temperlang/core/bytes.js").BytesBuilder} out
   */
  static encodeTo(value, out) {
    bytesBuilderAppendI16Le(out, value.#x);
    bytesBuilderAppendI16Le(out, value.#y);
  }

  /**
   * @param {Uint8Array} bytes
   * @param {number} offset
   * @returns {Point}
   */
  static decode(bytes, offset) {
    if (offset < 0) {
      panic(`index ${offset} out of bounds for length ${bytes.length}`);
    }
    if (((bytes.length - offset) | 0) < 4) {
      Point.truncated();
    }
    const x2 = bytesGetI16Le(bytes, offset);
    const y2 = bytesGetI16Le(bytes, (offset + 2) | 0);
    return new Point(x2, y2);
  }

  /**
   * @param {Uint8Array} bytes
   * @returns {Point}
   */
  static decodeExact(bytes) {
    if (bytes.length > 4) {
      Point.extraBytes();
    }
    return Point.decode(bytes, 0);
  }

  /** @returns {Uint8Array} */
  encode() {
    const out = bytesBuilderConstructor();
    Point.encodeTo(this, out);
    return bytesBuilderToBytes(out);
  }

  static truncated() {
    bubble();
  }

  static extraBytes() {
    bubble();
  }
}

/** @type {number} */
let Shape$byteSize;

class Shape extends type() {
  /** @type {boolean} */
  #closed;
  /** @type {number} */
  #id;
  /** @type {Point} */
  #origin;
  /** @type {readonly Point[]} */
  #corners;
  /** @type {Uint8Array} */
  #tag;
  /** @type {readonly number[]} */
  #weights;
  /** @type {readonly boolean[]} */
  #flags;

  /** @returns {number} */
  static get byteSize() {
    return Shape$byteSize;
  }

  /**
   * @param {{ closed: boolean, id: number, origin: Point, corners: readonly Point[], tag: Uint8Array, weights: readonly number[], flags: readonly boolean[] }} props
   * @returns {Shape}
   */
  static new(props) {
    return new Shape(props.closed, props.id, props.origin, props.corners, props.tag, props.weights, props.flags);
  }

  /**
   * @param {boolean} closed
   * @param {number} id
   * @param {Point} origin
   * @param {readonly Point[]} corners
   * @param {Uint8Array} tag
   * @param {readonly number[]} weights
   * @param {readonly boolean[]} flags
   */
  constructor(closed, id, origin, corners, tag, weights, flags) {
    super();
    this.#closed = closed;
    if (id < 0 || id > 65535) {
      panic(`value ${id} out of range for u16`);
    }
    this.#id = id;
    this.#origin = origin;
    if (corners.length !== 2) {
      panic(`Shape.corners needs length 2, not ${corners.length}`);
    }
    this.#corners = corners;
    if (tag.length !== 3) {
      panic(`Shape.tag needs length 3, not ${tag.length}`);
    }
    this.#tag = tag;
    if (weights.length !== 3) {
      panic(`Shape.weights needs length 3, not ${weights.length}`);
    }
    {
      const length = weights.length;
      let i = 0;
      while (i < length) {
        const e2 = listedGet(/** @type {number[]} */ (weights), i);
        i = (i + 1) | 0;
        if (e2 < 0 || e2 > 65535) {
          panic(`value ${e2} out of range for u16`);
        }
      }
    }
    this.#weights = weights;
    if (flags.length !== 2) {
      panic(`Shape.flags needs length 2, not ${flags.length}`);
    }
    this.#flags = flags;
  }

  /** @returns {boolean} */
  get closed() {
    return this.#closed;
  }

  /** @returns {number} */
  get id() {
    return this.#id;
  }

  /** @returns {Point} */
  get origin() {
    return this.#origin;
  }

  /** @returns {readonly Point[]} */
  get corners() {
    return this.#corners;
  }

  /** @returns {Uint8Array} */
  get tag() {
    return this.#tag;
  }

  /** @returns {readonly number[]} */
  get weights() {
    return this.#weights;
  }

  /** @returns {readonly boolean[]} */
  get flags() {
    return this.#flags;
  }

  /**
   * @param {Shape} value
   * @param {import("@temperlang/core/bytes.js").BytesBuilder} out
   */
  static encodeTo(value, out) {
    bytesBuilderAppendU8(out, value.#closed ? 1 : 0);
    {
      let i = 0;
      while (i < 2) {
        bytesBuilderAppendU8(out, 0);
        i = (i + 1) | 0;
      }
    }
    bytesBuilderAppendU16Be(out, value.#id);
    bytesBuilderAppendU8(out, 0);
    Point.encodeTo(value.#origin, out);
    {
      /** @type {readonly Point[]} */
      const list = value.#corners;
      const length = list.length;
      let i = 0;
      while (i < length) {
        const e = listedGet(/** @type {Point[]} */ (list), i);
        i = (i + 1) | 0;
        Point.encodeTo(e, out);
      }
    }
    bytesBuilderAppend(out, value.#tag);
    {
      /** @type {readonly number[]} */
      const list = value.#weights;
      const length = list.length;
      let i = 0;
      while (i < length) {
        const e2 = listedGet(/** @type {number[]} */ (list), i);
        i = (i + 1) | 0;
        bytesBuilderAppendU16Le(out, e2);
      }
    }
    {
      /** @type {readonly boolean[]} */
      const list = value.#flags;
      const length = list.length;
      let i = 0;
      while (i < length) {
        const e3 = listedGet(/** @type {boolean[]} */ (list), i);
        i = (i + 1) | 0;
        bytesBuilderAppendU8(out, e3 ? 1 : 0);
      }
    }
    bytesBuilderAppendU8(out, 0);
  }

  /**
   * @param {Uint8Array} bytes
   * @param {number} offset
   * @returns {Shape}
   */
  static decode(bytes, offset) {
    if (offset < 0) {
      panic(`index ${offset} out of bounds for length ${bytes.length}`);
    }
    if (((bytes.length - offset) | 0) < Shape.byteSize) {
      Shape.truncated();
    }
    const byte = bytesGetU8(bytes, offset);
    if (byte > 1) {
      Shape.badBoolean();
    }
    const closed2 = byte === 1;
    const id2 = bytesGetU16Be(bytes, (offset + 3) | 0);
    if (bytesGetU8(bytes, (offset + 5) | 0) !== 0) {
      Shape.badPadding();
    }
    const origin2 = Point.decode(bytes, (offset + 6) | 0);
    /** @type {Point[]} */
    const cornersBuilder = [];
    {
      let i2 = 0;
      while (i2 < 2) {
        const item = Point.decode(bytes, (((((offset + 6) | 0) + Point.byteSize) | 0) + Math.imul(i2, Point.byteSize)) | 0);
        cornersBuilder.push(item);
        i2 = (i2 + 1) | 0;
      }
    }
    /** @type {readonly Point[]} */
    const corners2 = listBuilderToList(cornersBuilder);
    const tag2 = bytesSlice(bytes, (((offset + 6) | 0) + Math.imul(Point.byteSize, 3)) | 0, (((((offset + 6) | 0) + Math.imul(Point.byteSize, 3)) | 0) + 3) | 0);
    /** @type {number[]} */
    const weightsBuilder = [];
    {
      let i3 = 0;
      while (i3 < 3) {
        const item2 = bytesGetU16Le(bytes, (((((offset + 9) | 0) + Math.imul(Point.byteSize, 3)) | 0) + Math.imul(i3, 2)) | 0);
        weightsBuilder.push(item2);
        i3 = (i3 + 1) | 0;
      }
    }
    /** @type {readonly number[]} */
    const weights2 = listBuilderToList(weightsBuilder);
    /** @type {boolean[]} */
    const flagsBuilder = [];
    {
      let i4 = 0;
      while (i4 < 2) {
        const byte2 = bytesGetU8(bytes, (((((offset + 15) | 0) + Math.imul(Point.byteSize, 3)) | 0) + Math.imul(i4, 1)) | 0);
        if (byte2 > 1) {
          Shape.badBoolean();
        }
        const item3 = byte2 === 1;
        flagsBuilder.push(item3);
        i4 = (i4 + 1) | 0;
      }
    }
    /** @type {readonly boolean[]} */
    const flags2 = listBuilderToList(flagsBuilder);
    if (bytesGetU8(bytes, (((offset + 17) | 0) + Math.imul(Point.byteSize, 3)) | 0) !== 0) {
      Shape.badPadding();
    }
    return new Shape(closed2, id2, origin2, corners2, tag2, weights2, flags2);
  }

  /**
   * @param {Uint8Array} bytes
   * @returns {Shape}
   */
  static decodeExact(bytes) {
    if (bytes.length > Shape.byteSize) {
      Shape.extraBytes();
    }
    return Shape.decode(bytes, 0);
  }

  /** @returns {Uint8Array} */
  encode() {
    const out = bytesBuilderConstructor();
    Shape.encodeTo(this, out);
    return bytesBuilderToBytes(out);
  }

  static truncated() {
    bubble();
  }

  static extraBytes() {
    bubble();
  }

  static badBoolean() {
    bubble();
  }

  static badPadding() {
    bubble();
  }
}

/** @type {number} */
let Marker$byteSize;

class Marker extends type() {
  /** @returns {number} */
  static get byteSize() {
    return Marker$byteSize;
  }

  /**
   * @param {Marker} value
   * @param {import("@temperlang/core/bytes.js").BytesBuilder} out
   */
  static encodeTo(value, out) {
  }

  /**
   * @param {Uint8Array} bytes
   * @param {number} offset
   * @returns {Marker}
   */
  static decode(bytes, offset) {
    if (offset < 0) {
      panic(`index ${offset} out of bounds for length ${bytes.length}`);
    }
    if (((bytes.length - offset) | 0) < 0) {
      Marker.truncated();
    }
    return new Marker();
  }

  /**
   * @param {Uint8Array} bytes
   * @returns {Marker}
   */
  static decodeExact(bytes) {
    if (bytes.length > 0) {
      Marker.extraBytes();
    }
    return Marker.decode(bytes, 0);
  }

  /** @returns {Uint8Array} */
  encode() {
    const out = bytesBuilderConstructor();
    Marker.encodeTo(this, out);
    return bytesBuilderToBytes(out);
  }

  static truncated() {
    bubble();
  }

  static extraBytes() {
    bubble();
  }
}

/** @type {number} */
let Ihdr$byteSize;

class Ihdr extends type() {
  /** @type {bigint} */
  #width;
  /** @type {bigint} */
  #height;
  /** @type {number} */
  #bitDepth;
  /** @type {number} */
  #colorType;
  /** @type {number} */
  #compressionMethod;
  /** @type {number} */
  #filterMethod;
  /** @type {number} */
  #interlaceMethod;

  /** @returns {number} */
  static get byteSize() {
    return Ihdr$byteSize;
  }

  /**
   * @param {{ width: bigint, height: bigint, bitDepth: number, colorType: number, compressionMethod: number, filterMethod: number, interlaceMethod: number }} props
   * @returns {Ihdr}
   */
  static new(props) {
    return new Ihdr(props.width, props.height, props.bitDepth, props.colorType, props.compressionMethod, props.filterMethod, props.interlaceMethod);
  }

  /**
   * @param {bigint} width
   * @param {bigint} height
   * @param {number} bitDepth
   * @param {number} colorType
   * @param {number} compressionMethod
   * @param {number} filterMethod
   * @param {number} interlaceMethod
   */
  constructor(width, height, bitDepth, colorType, compressionMethod, filterMethod, interlaceMethod) {
    super();
    if (width < 0n || width > 4294967295n) {
      panic(`value ${width.toString()} out of range for u32`);
    }
    this.#width = width;
    if (height < 0n || height > 4294967295n) {
      panic(`value ${height.toString()} out of range for u32`);
    }
    this.#height = height;
    if (bitDepth < 0 || bitDepth > 255) {
      panic(`value ${bitDepth} out of range for u8`);
    }
    this.#bitDepth = bitDepth;
    if (colorType < 0 || colorType > 255) {
      panic(`value ${colorType} out of range for u8`);
    }
    this.#colorType = colorType;
    if (compressionMethod < 0 || compressionMethod > 255) {
      panic(`value ${compressionMethod} out of range for u8`);
    }
    this.#compressionMethod = compressionMethod;
    if (filterMethod < 0 || filterMethod > 255) {
      panic(`value ${filterMethod} out of range for u8`);
    }
    this.#filterMethod = filterMethod;
    if (interlaceMethod < 0 || interlaceMethod > 255) {
      panic(`value ${interlaceMethod} out of range for u8`);
    }
    this.#interlaceMethod = interlaceMethod;
  }

  /** @returns {bigint} */
  get width() {
    return this.#width;
  }

  /** @returns {bigint} */
  get height() {
    return this.#height;
  }

  /** @returns {number} */
  get bitDepth() {
    return this.#bitDepth;
  }

  /** @returns {number} */
  get colorType() {
    return this.#colorType;
  }

  /** @returns {number} */
  get compressionMethod() {
    return this.#compressionMethod;
  }

  /** @returns {number} */
  get filterMethod() {
    return this.#filterMethod;
  }

  /** @returns {number} */
  get interlaceMethod() {
    return this.#interlaceMethod;
  }

  /**
   * @param {Ihdr} value
   * @param {import("@temperlang/core/bytes.js").BytesBuilder} out
   */
  static encodeTo(value, out) {
    bytesBuilderAppendU32Be(out, value.#width);
    bytesBuilderAppendU32Be(out, value.#height);
    bytesBuilderAppendU8(out, value.#bitDepth);
    bytesBuilderAppendU8(out, value.#colorType);
    bytesBuilderAppendU8(out, value.#compressionMethod);
    bytesBuilderAppendU8(out, value.#filterMethod);
    bytesBuilderAppendU8(out, value.#interlaceMethod);
  }

  /**
   * @param {Uint8Array} bytes
   * @param {number} offset
   * @returns {Ihdr}
   */
  static decode(bytes, offset) {
    if (offset < 0) {
      panic(`index ${offset} out of bounds for length ${bytes.length}`);
    }
    if (((bytes.length - offset) | 0) < 13) {
      Ihdr.truncated();
    }
    const width2 = bytesGetU32Be(bytes, offset);
    const height2 = bytesGetU32Be(bytes, (offset + 4) | 0);
    const bitDepth2 = bytesGetU8(bytes, (offset + 8) | 0);
    const colorType2 = bytesGetU8(bytes, (offset + 9) | 0);
    const compressionMethod2 = bytesGetU8(bytes, (offset + 10) | 0);
    const filterMethod2 = bytesGetU8(bytes, (offset + 11) | 0);
    const interlaceMethod2 = bytesGetU8(bytes, (offset + 12) | 0);
    return new Ihdr(width2, height2, bitDepth2, colorType2, compressionMethod2, filterMethod2, interlaceMethod2);
  }

  /**
   * @param {Uint8Array} bytes
   * @returns {Ihdr}
   */
  static decodeExact(bytes) {
    if (bytes.length > 13) {
      Ihdr.extraBytes();
    }
    return Ihdr.decode(bytes, 0);
  }

  /** @returns {Uint8Array} */
  encode() {
    const out = bytesBuilderConstructor();
    Ihdr.encodeTo(this, out);
    return bytesBuilderToBytes(out);
  }

  static truncated() {
    bubble();
  }

  static extraBytes() {
    bubble();
  }
}

/** @type {number} */
let WasmPreamble$byteSize;

class WasmPreamble extends type() {
  /** @type {Uint8Array} */
  #magic;
  /** @type {bigint} */
  #version;

  /** @returns {number} */
  static get byteSize() {
    return WasmPreamble$byteSize;
  }

  /**
   * @param {{ magic: Uint8Array, version: bigint }} props
   * @returns {WasmPreamble}
   */
  static new(props) {
    return new WasmPreamble(props.magic, props.version);
  }

  /**
   * @param {Uint8Array} magic
   * @param {bigint} version
   */
  constructor(magic, version) {
    super();
    if (magic.length !== 4) {
      panic(`WasmPreamble.magic needs length 4, not ${magic.length}`);
    }
    this.#magic = magic;
    if (version < 0n || version > 4294967295n) {
      panic(`value ${version.toString()} out of range for u32`);
    }
    this.#version = version;
  }

  /** @returns {Uint8Array} */
  get magic() {
    return this.#magic;
  }

  /** @returns {bigint} */
  get version() {
    return this.#version;
  }

  /**
   * @param {WasmPreamble} value
   * @param {import("@temperlang/core/bytes.js").BytesBuilder} out
   */
  static encodeTo(value, out) {
    bytesBuilderAppend(out, value.#magic);
    bytesBuilderAppendU32Le(out, value.#version);
  }

  /**
   * @param {Uint8Array} bytes
   * @param {number} offset
   * @returns {WasmPreamble}
   */
  static decode(bytes, offset) {
    if (offset < 0) {
      panic(`index ${offset} out of bounds for length ${bytes.length}`);
    }
    if (((bytes.length - offset) | 0) < 8) {
      WasmPreamble.truncated();
    }
    const magic2 = bytesSlice(bytes, offset, (offset + 4) | 0);
    const version2 = bytesGetU32Le(bytes, (offset + 4) | 0);
    return new WasmPreamble(magic2, version2);
  }

  /**
   * @param {Uint8Array} bytes
   * @returns {WasmPreamble}
   */
  static decodeExact(bytes) {
    if (bytes.length > 8) {
      WasmPreamble.extraBytes();
    }
    return WasmPreamble.decode(bytes, 0);
  }

  /** @returns {Uint8Array} */
  encode() {
    const out = bytesBuilderConstructor();
    WasmPreamble.encodeTo(this, out);
    return bytesBuilderToBytes(out);
  }

  static truncated() {
    bubble();
  }

  static extraBytes() {
    bubble();
  }
}

/** @type {number} */
let After$byteSize;

class After extends type() {
  /** @type {number} */
  #n;

  /** @returns {number} */
  static get byteSize() {
    return After$byteSize;
  }

  /** @param {number} n */
  constructor(n) {
    super();
    if (n < 0 || n > 65535) {
      panic(`value ${n} out of range for u16`);
    }
    this.#n = n;
  }

  /** @returns {number} */
  get n() {
    return this.#n;
  }

  /**
   * @param {After} value
   * @param {import("@temperlang/core/bytes.js").BytesBuilder} out
   */
  static encodeTo(value, out) {
    bytesBuilderAppendU16Be(out, value.#n);
  }

  /**
   * @param {Uint8Array} bytes
   * @param {number} offset
   * @returns {After}
   */
  static decode(bytes, offset) {
    if (offset < 0) {
      panic(`index ${offset} out of bounds for length ${bytes.length}`);
    }
    if (((bytes.length - offset) | 0) < 2) {
      After.truncated();
    }
    const n2 = bytesGetU16Be(bytes, offset);
    return new After(n2);
  }

  /**
   * @param {Uint8Array} bytes
   * @returns {After}
   */
  static decodeExact(bytes) {
    if (bytes.length > 2) {
      After.extraBytes();
    }
    return After.decode(bytes, 0);
  }

  /** @returns {Uint8Array} */
  encode() {
    const out = bytesBuilderConstructor();
    After.encodeTo(this, out);
    return bytesBuilderToBytes(out);
  }

  static truncated() {
    bubble();
  }

  static extraBytes() {
    bubble();
  }
}

/** @type {number} */
let Before$byteSize;

class Before extends type() {
  /** @type {number} */
  #tag;
  /** @type {After} */
  #after;

  /** @returns {number} */
  static get byteSize() {
    return Before$byteSize;
  }

  /**
   * @param {{ tag: number, after: After }} props
   * @returns {Before}
   */
  static new(props) {
    return new Before(props.tag, props.after);
  }

  /**
   * @param {number} tag
   * @param {After} after
   */
  constructor(tag, after) {
    super();
    if (tag < 0 || tag > 255) {
      panic(`value ${tag} out of range for u8`);
    }
    this.#tag = tag;
    this.#after = after;
  }

  /** @returns {number} */
  get tag() {
    return this.#tag;
  }

  /** @returns {After} */
  get after() {
    return this.#after;
  }

  /**
   * @param {Before} value
   * @param {import("@temperlang/core/bytes.js").BytesBuilder} out
   */
  static encodeTo(value, out) {
    bytesBuilderAppendU8(out, value.#tag);
    After.encodeTo(value.#after, out);
  }

  /**
   * @param {Uint8Array} bytes
   * @param {number} offset
   * @returns {Before}
   */
  static decode(bytes, offset) {
    if (offset < 0) {
      panic(`index ${offset} out of bounds for length ${bytes.length}`);
    }
    if (((bytes.length - offset) | 0) < Before.byteSize) {
      Before.truncated();
    }
    const tag2 = bytesGetU8(bytes, offset);
    const after2 = After.decode(bytes, (offset + 1) | 0);
    return new Before(tag2, after2);
  }

  /**
   * @param {Uint8Array} bytes
   * @returns {Before}
   */
  static decodeExact(bytes) {
    if (bytes.length > Before.byteSize) {
      Before.extraBytes();
    }
    return Before.decode(bytes, 0);
  }

  /** @returns {Uint8Array} */
  encode() {
    const out = bytesBuilderConstructor();
    Before.encodeTo(this, out);
    return bytesBuilderToBytes(out);
  }

  static truncated() {
    bubble();
  }

  static extraBytes() {
    bubble();
  }
}

/** @type {number} */
let Padded$byteSize;

class Padded extends type() {
  /** @type {readonly boolean[]} */
  #flags;

  /** @returns {number} */
  static get byteSize() {
    return Padded$byteSize;
  }

  /** @param {readonly boolean[]} flags */
  constructor(flags) {
    super();
    if (flags.length !== 2) {
      panic(`Padded.flags needs length 2, not ${flags.length}`);
    }
    this.#flags = flags;
  }

  /** @returns {readonly boolean[]} */
  get flags() {
    return this.#flags;
  }

  /**
   * @param {Padded} value
   * @param {import("@temperlang/core/bytes.js").BytesBuilder} out
   */
  static encodeTo(value, out) {
    {
      let i = 0;
      while (i < 3) {
        bytesBuilderAppendU8(out, 0);
        i = (i + 1) | 0;
      }
    }
    {
      /** @type {readonly boolean[]} */
      const list = value.#flags;
      const length = list.length;
      let i = 0;
      while (i < length) {
        const e = listedGet(/** @type {boolean[]} */ (list), i);
        i = (i + 1) | 0;
        bytesBuilderAppendU8(out, e ? 1 : 0);
      }
    }
    {
      let i = 0;
      while (i < 2) {
        bytesBuilderAppendU8(out, 0);
        i = (i + 1) | 0;
      }
    }
  }

  /**
   * @param {Uint8Array} bytes
   * @param {number} offset
   * @returns {Padded}
   */
  static decode(bytes, offset) {
    if (offset < 0) {
      panic(`index ${offset} out of bounds for length ${bytes.length}`);
    }
    if (((bytes.length - offset) | 0) < 7) {
      Padded.truncated();
    }
    {
      let i2 = 0;
      while (i2 < 3) {
        if (bytesGetU8(bytes, (offset + i2) | 0) !== 0) {
          Padded.badPadding();
        }
        i2 = (i2 + 1) | 0;
      }
    }
    /** @type {boolean[]} */
    const flagsBuilder = [];
    {
      let i3 = 0;
      while (i3 < 2) {
        const byte = bytesGetU8(bytes, (((offset + 3) | 0) + Math.imul(i3, 1)) | 0);
        if (byte > 1) {
          Padded.badBoolean();
        }
        const item = byte === 1;
        flagsBuilder.push(item);
        i3 = (i3 + 1) | 0;
      }
    }
    /** @type {readonly boolean[]} */
    const flags2 = listBuilderToList(flagsBuilder);
    return new Padded(flags2);
  }

  /**
   * @param {Uint8Array} bytes
   * @returns {Padded}
   */
  static decodeExact(bytes) {
    if (bytes.length > 7) {
      Padded.extraBytes();
    }
    return Padded.decode(bytes, 0);
  }

  /** @returns {Uint8Array} */
  encode() {
    const out = bytesBuilderConstructor();
    Padded.encodeTo(this, out);
    return bytesBuilderToBytes(out);
  }

  static truncated() {
    bubble();
  }

  static extraBytes() {
    bubble();
  }

  static badBoolean() {
    bubble();
  }

  static badPadding() {
    bubble();
  }
}

Ints$byteSize = 22;
const ints = new Ints(255, -128, 65535, -2, -1, 258, 4294967295n, 16909060n);
const intBytes = ints.encode();
console.log(`Ints ${Ints.byteSize}: ${hex(intBytes)}`);
/** @type {Ints} */
let intsBack;
try {
  intsBack = Ints.decodeExact(intBytes);
} catch {
  intsBack = panic();
}
console.log(`${intsBack.a} ${intsBack.b} ${intsBack.c} ${intsBack.d} ${intsBack.e} ${intsBack.f} ${intsBack.g.toString()} ${intsBack.h.toString()}`);
Wide$byteSize = 36;
const two = 2.0;
const largest = (two - two ** -23.0) * two ** 127.0;
const int64Min_ = clampInt64(-9223372036854775807n - 1n);
const wide = new Wide(int64Min_, -1n, 0.3333333333333333, 1.5, Object.freeze([largest + two ** 102.0, -0.0]));
const wideBytes = wide.encode();
console.log(`Wide ${Wide.byteSize}: ${hex(wideBytes)}`);
const top = listedGet(/** @type {number[]} */ (wide.e), 0);
console.log(`${wide.a.toString()} ${wide.b.toString()} ${float64ToString(wide.c)} ${eqFloat64(wide.c, 0.3333333333333333)} ${eqFloat64(top, largest)}`);
/** @type {Wide} */
let wideBack;
try {
  wideBack = Wide.decodeExact(wideBytes);
} catch {
  wideBack = panic();
}
console.log(`${wideBack.a === wide.a} ${wideBack.b.toString()} ${eqFloat64(wideBack.c, wide.c)} ${float64ToString(wideBack.d)} ${eqFloat64(listedGet(/** @type {number[]} */ (wideBack.e), 0), listedGet(/** @type {number[]} */ (wide.e), 0))} ${float64ToString(listedGet(/** @type {number[]} */ (wideBack.e), 1))}`);
const nans = bytesBuilderConstructor();
bytesBuilderAppendI64Le(nans, 0n);
bytesBuilderAppendU64BitsLe(nans, 0n);
bytesBuilderAppendU32Le(nans, 2143289345n);
bytesBuilderAppendU64BitsBe(nans, 9218868437227405313n);
bytesBuilderAppendU32Be(nans, 2143289345n);
bytesBuilderAppendU32Be(nans, 0n);
const nanBytes = bytesBuilderToBytes(nans);
/** @type {Wide} */
let nanWide;
try {
  nanWide = Wide.decodeExact(nanBytes);
} catch {
  nanWide = panic();
}
console.log(`${float64ToString(nanWide.c)} ${float64ToString(nanWide.d)} ${float64ToString(listedGet(/** @type {number[]} */ (nanWide.e), 0))}`);
console.log(hex(nanBytes));
console.log(hex(nanWide.encode()));
console.log(hex(new Wide(0n, 0n, NaN, NaN, Object.freeze([NaN, 0.0])).encode()));
Point$byteSize = 4;
Shape$byteSize = (18 + Math.imul(Point.byteSize, 3)) | 0;
const shape = new Shape(true, 258, new Point(-1, 2), Object.freeze([new Point(1, 0), new Point(0, -2)]), bytesOf(Object.freeze([65, 66, 67])), Object.freeze([1, 256, 65535]), Object.freeze([false, true]));
const shapeBytes = shape.encode();
console.log(`Shape ${Shape.byteSize}: ${hex(shapeBytes)}`);
/** @type {Shape} */
let shapeBack;
try {
  shapeBack = Shape.decode(shapeBytes, 0);
} catch {
  shapeBack = panic();
}
console.log(`${shapeBack.closed} ${shapeBack.id} ${shapeBack.origin.x},${shapeBack.origin.y} ${listedGet(/** @type {Point[]} */ (shapeBack.corners), 1).y} ${hex(shapeBack.tag)} ${listedGet(/** @type {number[]} */ (shapeBack.weights), 2)} ${listedGet(/** @type {boolean[]} */ (shapeBack.flags), 1)}`);
console.log(`again: ${bytesEq(shapeBack.encode(), shapeBytes)}`);
/** @type {Point} */
let point;
try {
  point = Point.decode(bytesOf(Object.freeze([9, 9, 1, 0, 2, 0])), 2);
} catch {
  point = panic();
}
console.log(`point at 2: ${point.x},${point.y}`);
console.log(`short: ${tryShape(bytesSlice(shapeBytes, 0, 29))}`);
/** @type {string} */
let t$2;
try {
  Point.decode(intBytes, intBytes.length);
  t$2 = "decoded";
} catch {
  t$2 = "failed";
}
console.log(`at the end: ${t$2}`);
console.log(`bad Boolean: ${tryShape(changed(0, 2))}`);
console.log(`checked padding: ${tryShape(changed(5, 1))}`);
console.log(`checked trailing padding: ${tryShape(changed(29, 1))}`);
console.log(`unchecked padding: ${tryShape(changed(1, 7))}`);
const longer = bytesOf(Object.freeze([1, 2, 3, 4, 5]));
/** @type {string} */
let t$3;
try {
  Point.decodeExact(longer);
  t$3 = "decoded";
} catch {
  t$3 = "failed";
}
console.log(`exact, extra byte: ${t$3}`);
/** @type {Point} */
let t$4;
try {
  t$4 = Point.decode(longer, 0);
} catch {
  t$4 = panic();
}
console.log(`prefix of longer: ${t$4.y}`);
Marker$byteSize = 0;
const t$6 = Marker.byteSize;
/** @type {string} */
let t$5;
try {
  Marker.decode(intBytes, intBytes.length);
  t$5 = "decoded";
} catch {
  t$5 = "failed";
}
console.log(`no bytes, at the end: ${t$6} ${t$5}`);
Ihdr$byteSize = 13;
const chunk = bytesOf(Object.freeze([0, 0, 0, 64, 0, 0, 0, 78, 8, 6, 0, 0, 0]));
/** @type {Ihdr} */
let ihdr;
try {
  ihdr = Ihdr.decodeExact(chunk);
} catch {
  ihdr = panic();
}
console.log(`IHDR ${Ihdr.byteSize}: ${ihdr.width.toString()} x ${ihdr.height.toString()}, depth ${ihdr.bitDepth}, color type ${ihdr.colorType}, interlace ${ihdr.interlaceMethod}`);
console.log(`${hex(ihdr.encode())} ${bytesEq(ihdr.encode(), ihdrByHand(ihdr))} ${bytesEq(ihdr.encode(), chunk)}`);
WasmPreamble$byteSize = 8;
const wasmMagic = bytesOf(Object.freeze([0, 97, 115, 109]));
const module = bytesOf(Object.freeze([0, 97, 115, 109, 1, 0, 0, 0, 1, 4]));
/** @type {WasmPreamble} */
let preamble;
try {
  preamble = WasmPreamble.decode(module, 0);
} catch {
  preamble = panic();
}
console.log(`wasm ${isWasm(module)} ${isWasm(chunk)} version ${preamble.version.toString()}`);
console.log(hex(new WasmPreamble(preamble.magic, 1n).encode()));
After$byteSize = 2;
Before$byteSize = (1 + After.byteSize) | 0;
const before = new Before(1, new After(2));
/** @type {Before} */
let beforeBack;
try {
  beforeBack = Before.decodeExact(before.encode());
} catch {
  beforeBack = panic();
}
console.log(`Before ${Before.byteSize}: ${hex(before.encode())} ${beforeBack.after.n}`);
Padded$byteSize = 7;
const padded = new Padded(Object.freeze([true, false]));
const paddedBytes = padded.encode();
console.log(`Padded ${Padded.byteSize}: ${hex(paddedBytes)}`);
console.log(`wide checked padding: ${paddedChanged(2)}`);
console.log(`bad Boolean in a list: ${paddedChanged(4)}`);
console.log(`unchecked trailing padding: ${paddedChanged(6)}`);
const tooWide = new Ihdr(4294967296n, 78n, 8, 6, 0, 0, 0);
console.log(`made ${tooWide.width.toString()}`);
