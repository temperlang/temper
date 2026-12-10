import {
  bytesBuilderAppendU8,
  bytesBuilderConstructor,
  bytesBuilderToBytes,
  bytesEq,
  bytesSlice,
  listedGet,
  stringToUtf8,
} from "@temperlang/core";
import {
  BytesReader,
  appendUleb128,
  appendZigzag,
  compareUnsigned,
  divUnsigned,
  fromBase64,
  fromBase64Url,
  fromHex,
  remUnsigned,
  toBase64,
  toBase64Url,
  toHex,
  toUnsignedString,
  zigzagDecode,
  zigzagEncode,
} from "@temperlang/std/binary";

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

{
  let n = 0;
  while (n <= 6) {
    const bytes = bytesSlice(stringToUtf8("foobar"), 0, n);
    const base64 = toBase64(bytes);
    /** @type {Uint8Array} */
    let back;
    try {
      back = fromBase64(base64);
    } catch {
      back = bytesOf(Object.freeze([238]));
    }
    const digits = toHex(bytes);
    /** @type {Uint8Array} */
    let again;
    try {
      again = fromHex(digits);
    } catch {
      again = bytesOf(Object.freeze([238]));
    }
    console.log(`[${base64}] [${digits}] ${bytesEq(back, bytes)} ${bytesEq(again, bytes)}`);
    n = (n + 1) | 0;
  }
}
const foobar = stringToUtf8("foobar");
/** @type {Uint8Array} */
let upper;
try {
  upper = fromHex("666F6F626172");
} catch {
  upper = bytesOf(Object.freeze([]));
}
console.log(bytesEq(upper, foobar).toString());
{
  /** @type {readonly string[]} */
  const list = Object.freeze(["Zm9v YmFy", "Zg=", "Zg===", "Zm9vYg==Zg==", "Zh==", "Zm8_", "Z"]);
  const length = list.length;
  let i3 = 0;
  while (i3 < length) {
    const text = listedGet(/** @type {string[]} */ (list), i3);
    i3 = (i3 + 1) | 0;
    const t$1 = text;
    /** @type {Uint8Array} */
    let t$0;
    try {
      t$0 = fromBase64(text);
    } catch {
      t$0 = bytesOf(Object.freeze([]));
    }
    console.log(`${t$1}: ${t$0.length}`);
  }
}
const ff = bytesOf(Object.freeze([255, 254]));
/** @type {Uint8Array} */
let urlDecoded;
try {
  urlDecoded = fromBase64Url("__4");
} catch {
  urlDecoded = bytesOf(Object.freeze([]));
}
/** @type {Uint8Array} */
let urlPadded;
try {
  urlPadded = fromBase64Url("__4=");
} catch {
  urlPadded = bytesOf(Object.freeze([]));
}
console.log(`${toBase64(ff)} ${toBase64Url(ff)} ${toHex(urlDecoded)} ${urlPadded.length}`);
/** @type {Uint8Array} */
let odd;
try {
  odd = fromHex("abc");
} catch {
  odd = bytesOf(Object.freeze([]));
}
/** @type {Uint8Array} */
let spaced;
try {
  spaced = fromHex("ab cd");
} catch {
  spaced = bytesOf(Object.freeze([]));
}
/** @type {Uint8Array} */
let mixed;
try {
  mixed = fromHex("ABcd");
} catch {
  mixed = bytesOf(Object.freeze([]));
}
console.log(`${odd.length} ${spaced.length} ${toHex(mixed)}`);
const out = bytesBuilderConstructor();
appendUleb128(out, 624485n);
appendUleb128(out, 150n);
appendUleb128(out, -1n);
{
  /** @type {readonly bigint[]} */
  const list2 = Object.freeze([0n, -1n, 1n, -2n, 2147483647n, -2147483648n]);
  const length2 = list2.length;
  let i4 = 0;
  while (i4 < length2) {
    const v = listedGet(/** @type {bigint[]} */ (list2), i4);
    i4 = (i4 + 1) | 0;
    appendZigzag(out, v);
  }
}
const varints = bytesBuilderToBytes(out);
console.log(toHex(varints));
const reader = new BytesReader(varints);
/** @type {bigint} */
let t$2;
try {
  t$2 = reader.readUleb128();
} catch {
  t$2 = -9n;
}
const t$4 = t$2.toString();
/** @type {bigint} */
let t$3;
try {
  t$3 = reader.readUleb128();
} catch {
  t$3 = -9n;
}
const t$6 = t$3.toString();
/** @type {bigint} */
let t$5;
try {
  t$5 = reader.readUleb128();
} catch {
  t$5 = -9n;
}
console.log(`${t$4} ${t$6} ${toUnsignedString(t$5)} ${reader.position}`);
const zigzags = [""];
{
  let i = 0;
  while (i < 6) {
    const t$8 = zigzags;
    /** @type {bigint} */
    let t$7;
    try {
      t$7 = reader.readZigzag();
    } catch {
      t$7 = -9n;
    }
    t$8[0] += ` ${t$7.toString()}`;
    i = (i + 1) | 0;
  }
}
console.log(`zigzag:${zigzags[0]} ${reader.remaining}`);
console.log(`${zigzagEncode(2147483647n).toString()} ${zigzagEncode(-2147483648n).toString()} ${zigzagDecode(4294967295n).toString()}`);
const sixtyFiveBits = bytesBuilderConstructor();
{
  let i2 = 0;
  while (i2 < 9) {
    bytesBuilderAppendU8(sixtyFiveBits, 128);
    i2 = (i2 + 1) | 0;
  }
}
bytesBuilderAppendU8(sixtyFiveBits, 2);
const tooLong = new BytesReader(bytesBuilderToBytes(sixtyFiveBits));
const truncated = new BytesReader(bytesOf(Object.freeze([1, 229, 142])), 1);
/** @type {bigint} */
let t$9;
try {
  t$9 = tooLong.readUleb128();
} catch {
  t$9 = -9n;
}
const t$11 = t$9.toString();
const t$12 = tooLong.position;
/** @type {bigint} */
let t$10;
try {
  t$10 = truncated.readUleb128();
} catch {
  t$10 = -9n;
}
console.log(`${t$11} ${t$12} ${t$10.toString()} ${truncated.position}`);
const r = new BytesReader(bytesOf(Object.freeze([1, 2, 3, 4, 5])));
/** @type {number} */
let t$13;
try {
  t$13 = r.readU16Be();
} catch {
  t$13 = -1;
}
/** @type {number} */
let t$14;
try {
  t$14 = r.readU16Le();
} catch {
  t$14 = -1;
}
/** @type {number} */
let t$15;
try {
  t$15 = r.readU16Be();
} catch {
  t$15 = -1;
}
const t$17 = r.position;
const t$18 = r.remaining;
/** @type {Uint8Array} */
let t$16;
try {
  t$16 = r.readBytes(1);
} catch {
  t$16 = bytesOf(Object.freeze([]));
}
console.log(`${t$13} ${t$14} ${t$15} ${t$17} ${t$18} ${toHex(t$16)} ${r.remaining}`);
console.log(`${toUnsignedString(-1n)} ${compareUnsigned(-1n, 1n)} ${compareUnsigned(1n, -1n)} ${compareUnsigned(-2n, -2n)}`);
/** @type {bigint} */
let tenth;
try {
  tenth = divUnsigned(-1n, 10n);
} catch {
  tenth = 0n;
}
/** @type {bigint} */
let lastDigit;
try {
  lastDigit = remUnsigned(-1n, 10n);
} catch {
  lastDigit = 0n;
}
/** @type {bigint} */
let byHuge;
try {
  byHuge = divUnsigned(-1n, -2n);
} catch {
  byHuge = 0n;
}
/** @type {bigint} */
let smallByHuge;
try {
  smallByHuge = divUnsigned(5n, -2n);
} catch {
  smallByHuge = 0n;
}
console.log(`${tenth.toString()} ${lastDigit.toString()} ${byHuge.toString()} ${smallByHuge.toString()}`);
