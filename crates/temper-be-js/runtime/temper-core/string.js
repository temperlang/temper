import {
    indexOutOfBounds, INT32_MAX, INT32_MIN, INT64_MAX, INT64_MIN, InvalidCodePoint, panic,
    parseBigInt, ParseError
} from "./core.js";

/**
 * Implements extension method core.type String.fromCodePoint()
 * @param {number} codePoint
 * @returns {string}
 */
export const stringFromCodePoint = (codePoint) => {
    requireScalarValue(codePoint);
    return String.fromCodePoint(codePoint);
};

/**
 * Implements extension method core.type String.fromCodePoints()
 * @param {number[]} codePoints
 * @returns {string}
 */
export const stringFromCodePoints = (codePoints) => {
    for (const codePoint of codePoints) {
        requireScalarValue(codePoint);
    }
    // In chunks, as spreading overflows the stack past about 120,000.
    const chunk = 8192;
    if (codePoints.length <= chunk) {
        return String.fromCodePoint(...codePoints);
    }
    const parts = [];
    for (let i = 0; i < codePoints.length; i += chunk) {
        parts.push(String.fromCodePoint(...codePoints.slice(i, i + chunk)));
    }
    return parts.join("");
};

/**
 * Implements extension method core.type String.get isEmpty()
 * @param {string} s
 * @returns {boolean}
 */
export const stringIsEmpty = (s) => {
    return s === "";
};

/**
 * Implements extension method core.type String.split()
 * @param {string} s
 * @param {string | undefined} separator
 * @returns {string[]}
 */
export const stringSplit = (s, separator) => {
    return separator ? s.split(separator).map((s) => s) : Array.from(s);
};

/**
 * Implements extension method core.type String.toFloat64(), throwing a
 * `ParseError` for other text.
 * @param {string} s
 * @returns {number}
 */
export const stringToFloat64 = (s) => {
    // TODO Consider JSON.parse + bonus constants instead? Faster or not?
    if (!/^\s*-?(?:\d+(?:\.\d+)?(?:[eE][-+]?\d+)?|NaN|Infinity)\s*$/.test(s)) {
        throw new ParseError("invalid Float64");
    }
    return Number(s);
};

/**
 * Whether `radix` is one `toInt32` and `toInt64` take, 2 through 36, as on
 * every backend: `parseInt` reads 0 as 10.
 * @param {number} radix
 * @returns {boolean}
 */
const validRadix = (radix) => radix >= 2 && radix <= 36;

/**
 * Implements extension method core.type String.toInt32(), throwing a
 * `ParseError` for other text or a value out of range.
 * @param {string} s
 * @param {number?} radix
 * @returns {number}
 */
export const stringToInt32 = (s, radix) => {
    // This currently maybe allocates for trim and then also for check.
    // TODO Avoid that with manual char checks? Arbitrary base makes regex harder.
    s = s.trim();
    radix = radix ?? 10;
    if (!validRadix(radix)) {
        throw new ParseError("invalid Int32");
    }
    const result = parseInt(s, radix);
    // This check also catches nan.
    if (!(result >= INT32_MIN && result <= INT32_MAX)) {
        throw new ParseError("invalid Int32");
    }
    const trimmed = s.slice(0, s.length - 1);
    if (parseInt(trimmed, radix) === result) {
        // Extraneous junk was ignored that we disallow.
        throw new ParseError("invalid Int32");
    }
    return result;
};

/**
 * Implements extension method core.type String.toInt64(), throwing a
 * `ParseError` for other text or a value out of range.
 * @param {string} s
 * @param {number?} radix
 * @returns {bigint}
 */
export const stringToInt64 = (s, radix) => {
    const result = validRadix(radix ?? 10) ? parseBigInt(s, radix) : null;
    if (result === null || result < INT64_MIN || result > INT64_MAX) {
        throw new ParseError("invalid Int64");
    }
    return result;
};

/**
 * @param {string} s
 * @param {number} begin
 * @param {number} end
 * @returns {number}
 */
export const stringCountBetween = (s, begin, end) => {
    let count = 0;
    for (let i = begin; i < end; ++i) {
        let cp = s.codePointAt(i);
        if (cp !== undefined) {
            count += 1;
            i += !!(cp >>> 16); // skip over trailing surrogate
        }
    }
    return count;
};

/**
 * @param {string} s
 * @param {number} i
 * @returns {number}
 */
export const stringGet = (s, i) => {
    const c = s.codePointAt(i);
    if (c === undefined) {
        return indexOutOfBounds(i, s.length);
    }
    return c;
};

/**
 * @param {string} s
 * @param {number} begin
 * @param {number} end
 * @param {number} minCount
 * @returns {boolean}
 */
export const stringHasAtLeast = (s, begin, end, minCount) => {
    let { length } = s;
    begin = Math.min(begin, length);
    end = Math.max(begin, Math.min(end, length));
    let nUtf16 = end - begin;
    if (nUtf16 < minCount) { return false; }
    if (nUtf16 >= minCount * 2) { return true; }
    // Fall back to an early-outing version of countBetween.
    let count = 0;
    for (let i = begin; i < end; ++i) {
        let cp = s.codePointAt(i);
        if (cp !== undefined) {
            count += 1;
            i += !!(cp >>> 16); // skip over trailing surrogate
            if (count >= minCount) { return true; }
        }
    }
    return count >= minCount;
};

/**
 * @param {string} s
 * @param {number} i
 * @returns {number}
 */
export const stringNext = (s, i) => {
    let iNext = Math.min(s.length, Math.max(0, i));
    let cp = s.codePointAt(i);
    if (cp !== undefined) {
        iNext += 1 + !!(cp >>> 16);
    }
    return iNext;
};

/**
 * @param {string} s
 * @param {number} i
 * @returns {number}
 */
export const stringPrev = (s, i) => {
    let iPrev = Math.min(s.length, Math.max(0, i));
    if (iPrev) {
        iPrev -= 1;
        if (iPrev && s.codePointAt(iPrev - 1) >>> 16) {
            iPrev -= 1;
        }
    }
    return iPrev;
};

/**
 * @param {string} s
 * @param {number} i
 * @param {number} by
 * @returns {number}
 */
export const stringStep = (s, i, by) => {
    let step = by >= 0 ? stringNext : stringPrev;
    by = Math.abs(by);
    for (let j = 0; j < by; j += 1) {
        const iOld = i;
        i = step(s, i);
        if (i == iOld) {
            break;
        }
    }
    return i;
};

/**
 * @param {string} s
 * @param {(number) => void} f
 */
export const stringForEach = (s, f) => {
    let { length } = s;
    for (let i = 0; i < length; ++i) {
        let cp = s.codePointAt(i);
        f(cp);
        if (cp >>> 16) {
            ++i; // Skip both surrogates
        }
    }
};

export const stringIndexNone = -1;

/**
 * Casts a *StringIndexOption* to a *StringIndex*
 *
 * @param {number} i a string index or no string index
 * @returns {number} i if it's a valid StringIndex.
 */
export const requireStringIndex = (i) => {
    if (i >= 0) { return i; }
    panic(`Expected StringIndex, not ${i}`);
};

/**
 * Casts a *StringIndexOption* to a *NoStringIndex*.
 * @param {number} i a string index or no string index
 * @returns {number} i if it's valid NoStringIndex.
 */
export const requireNoStringIndex = (i) => {
    if (i < 0) { return i; }
    panic(`Expected NoStringIndex, not ${i}`);
};

/**
 * @param {string[]} s
 * @param {number} c
 */
export const stringBuilderAppendCodePoint = (s, c) => {
    requireScalarValue(c);
    s[0] += String.fromCodePoint(c);
}

/**
 * @param {number} c
 */
const requireScalarValue = (c) => {
    if (c < 0 || c > 0x10FFFF || (c >= 0xD800 && c <= 0xDFFF)) {
        throw new InvalidCodePoint();
    }
}
