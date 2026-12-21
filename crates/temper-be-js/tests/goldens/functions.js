import {
  adaptAwaiter,
  clampInt64,
  cmpFloat64,
  float64ToString,
  listedFilter,
  listedGet,
  listedJoin,
  listedMap,
  listedReduce,
  listedReduceFrom,
  listedSorted,
  mapConstructor,
  mappedForEach,
  mappedToListWith,
  modIntInt,
  pairConstructor,
  stringGet,
  stringNext,
  stringPrev,
  type,
} from "@temperlang/core";

/**
 * @param {number} start
 * @returns {Counter}
 */
function makeCounter(start) {
  let count = start;
  /** @returns {number} */
  function fn() {
    count = (count + 1) | 0;
    return count;
  }
  return fn;
}

/**
 * @param {IntOp} f
 * @returns {IntOp}
 */
function twice(f) {
  return (x) => f(f(x));
}

/**
 * @param {IntOp} f
 * @param {number} x
 * @returns {number}
 */
function applyTo(f, x) {
  return f(x);
}

/**
 * @param {number} x
 * @returns {number}
 */
function addOne(x) {
  return (x + 1) | 0;
}

/**
 * @param {number} steps
 * @param {() => Generator<{}>} body
 */
function drive(steps, body) {
  /** @type {Generator<{}>} */
  const g = body();
  {
    let s = 0;
    while (s < steps) {
      g.next();
      s = (s + 1) | 0;
    }
  }
}

/**
 * @param {readonly number[]} xs
 * @param {number} least
 * @returns {number}
 */
function sumFrom(xs, least) {
  let sum = 0;
  {
    const length = xs.length;
    let i = 0;
    while (i < length) {
      const x = listedGet(/** @type {number[]} */ (xs), i);
      i = (i + 1) | 0;
      if (x < least) {
        continue;
      }
      sum = (sum + x) | 0;
    }
  }
  return sum;
}

/**
 * @param {string} s
 * @returns {number}
 */
function doubles(s) {
  let n = 0;
  const end = s.length;
  {
    let i = 0;
    let prev = i;
    while (i - end < 0) {
      if (prev - i < 0 && stringGet(s, prev) === stringGet(s, i)) {
        n = (n + 1) | 0;
      }
      prev = i;
      i = stringNext(s, i);
    }
  }
  return n;
}

/**
 * @param {number} x
 * @returns {number}
 */
function climb(x) {
  /** @type {number} */
  let d;
  if (x === 0) {
    /**
     * @param {number} n
     * @returns {number}
     */
    function down(n) {
      if (n <= x) {
        return 0;
      } else {
        return (down((n - 1) | 0) + 1) | 0;
      }
    }
    d = down(3);
  } else {
    return -1;
  }
  d = (d + 1) | 0;
  {
    if (d === 4) {
      const top = (d + 1) | 0;
      /**
       * @param {number} n
       * @returns {number}
       */
      function up(n) {
        if (n >= top) {
          return n;
        } else {
          return up((n + 1) | 0);
        }
      }
      return up(d);
    } else {
      return d;
    }
  }
}

/**
 * @param {number} limit
 * @returns {IntOp}
 */
function parity(limit) {
  let calls = 0;
  /**
   * @param {number} n
   * @returns {boolean}
   */
  function isEven(n) {
    calls = (calls + 1) | 0;
    if (n === 0) {
      return true;
    } else {
      return isOdd((n - 1) | 0);
    }
  }
  /**
   * @param {number} n2
   * @returns {boolean}
   */
  function isOdd(n2) {
    if (n2 !== 0) {
      return isEven((n2 - 1) | 0);
    } else {
      return false;
    }
  }
  /**
   * @param {number} n3
   * @returns {number}
   */
  function fn3(n3) {
    if (n3 <= limit && isEven(n3)) {
      return calls;
    } else {
      return -calls | 0;
    }
  }
  return fn3;
}

/**
 * @param {number} seed
 * @returns {Counter}
 */
function escaping(seed) {
  let v = seed;
  /**
   * @param {number} n
   * @returns {Counter}
   */
  function ping(n) {
    if (n <= 0) {
      /** @returns {number} */
      function fn2() {
        v = (v + 1) | 0;
        return pong(v);
      }
      return fn2;
    } else {
      return ping((n - 1) | 0);
    }
  }
  /**
   * @param {number} k
   * @returns {number}
   */
  function pong(k) {
    v = (v + 1) | 0;
    return Math.imul(k, 2);
  }
  return ping(3);
}

/**
 * @param {string} s
 * @returns {boolean}
 */
function stringIsPalindrome(s) {
  let i = 0;
  let j = s.length;
  while (i - j < 0) {
    j = stringPrev(s, j);
    if (stringGet(s, i) !== stringGet(s, j)) {
      return false;
    }
    i = stringNext(s, i);
  }
  return true;
}

/**
 * @param {number | null} n
 * @returns {number}
 */
function intOrZero(n) {
  {
    if (n == null) {
      return 0;
    } else {
      return n;
    }
  }
}

/**
 * @template T
 * @param {readonly T[]} ls
 * @param {T} d
 * @returns {T}
 */
function listFirstOr(ls, d) {
  if (!ls.length) {
    return d;
  } else {
    return listedGet(/** @type {T[]} */ (ls), 0);
  }
}

/**
 * @param {string} s
 * @param {number} n
 * @param {string | null} [fill]
 * @returns {string}
 */
function stringPadded(s, n, fill) {
  fill ??= ".";
  let out = s;
  {
    let i = 0;
    while (i < n) {
      out = out + fill;
      i = (i + 1) | 0;
    }
  }
  return out;
}

/**
 * @param {Gate} g
 * @param {string} s
 * @returns {string}
 */
function gatePassed(g, s) {
  return `${s} ${g.allows(1)}`;
}

/**
 * @template T
 * @template O
 * @param {readonly T[]} ls
 * @param {(arg0: T) => O} f
 * @returns {O}
 */
function listFirstThrough(ls, f) {
  return f(listedGet(/** @type {T[]} */ (ls), 0));
}

/**
 * @param {readonly number[]} xs
 * @param {(arg0: number) => boolean} keep
 * @returns {readonly number[]}
 */
function kept(xs, keep) {
  return listedFilter(/** @type {number[]} */ (xs), keep);
}

/**
 * @param {readonly number[]} xs
 * @param {(arg0: number, arg1: number) => number} order
 * @returns {readonly number[]}
 */
function ordered(xs, order) {
  return listedSorted(/** @type {number[]} */ (xs), order);
}

/**
 * @param {readonly number[]} xs
 * @param {(arg0: number, arg1: number) => number} add
 * @returns {number}
 */
function summed(xs, add) {
  return listedReduceFrom(/** @type {number[]} */ (xs), 0, add);
}

/**
 * @param {Map<string, number>} m
 * @param {(arg0: string, arg1: number) => string} show
 * @returns {readonly string[]}
 */
function shown(m, show) {
  return mappedToListWith(m, show);
}

/**
 * @param {Map<string, number>} m
 * @param {(arg0: string, arg1: number) => void} see
 */
function visited(m, see) {
  mappedForEach(m, see);
}

/**
 * @param {number} a
 * @param {number} b
 * @returns {number}
 */
function backwards(a, b) {
  return (b - a) | 0;
}

/**
 * @param {number | null} n
 * @returns {number}
 */
function orZero(n) {
  {
    if (n == null) {
      return 0;
    } else {
      return n;
    }
  }
}

/**
 * @param {MaybeInt} m
 * @param {number} n
 * @returns {number}
 */
function orLess(m, n) {
  {
    const subject = m(n);
    if (subject == null) {
      return -1;
    } else {
      return subject;
    }
  }
}

/**
 * @param {readonly number[]} xs
 * @param {(arg0: number) => number} f
 * @returns {readonly number[]}
 */
function scaleAll(xs, f) {
  return listedMap(/** @type {number[]} */ (xs), f);
}

/**
 * @param {readonly string[]} xs
 * @param {(arg0: string) => number} f
 * @returns {readonly number[]}
 */
function sizeAll(xs, f) {
  return listedMap(/** @type {string[]} */ (xs), f);
}

/**
 * @param {readonly number[]} xs
 * @param {(arg0: number) => string} f
 * @returns {readonly string[]}
 */
function nameAll(xs, f) {
  return listedMap(/** @type {number[]} */ (xs), f);
}

/**
 * @param {readonly number[]} xs
 * @param {(arg0: number) => number} f
 * @returns {readonly number[]}
 */
function halveAll(xs, f) {
  return listedMap(/** @type {number[]} */ (xs), f);
}

/**
 * @template T
 * @param {(arg0: T) => T} f
 * @param {T} x
 * @returns {T}
 */
function mapTwice(f, x) {
  return f(f(x));
}

/**
 * @param {number} k
 * @returns {(arg0: number) => number}
 */
function scaler(k) {
  return (x) => x * k;
}

/**
 * @param {number} n
 * @param {((arg0: number) => number) | null} [f]
 * @returns {number}
 */
function bumpWith(n, f) {
  f ??= addOne;
  return f(n);
}

/**
 * @param {((arg0: number) => boolean) | null} maybe
 * @returns {(arg0: number) => boolean}
 */
function orNever(maybe) {
  {
    if (maybe == null) {
      return (x) => false;
    } else {
      return maybe;
    }
  }
}

function primitiveRoles() {
  /** @type {(arg0: number) => number} */
  const incr = addOne;
  /** @type {(arg0: number) => number} */
  const doubleIt = scaler(2.0);
  /**
   * @param {bigint} n
   * @returns {bigint}
   */
  function wide(n) {
    return clampInt64(n * 3n);
  }
  /**
   * @param {number} x
   * @returns {boolean}
   */
  function tiny(x) {
    return cmpFloat64(x, 1.0) < 0;
  }
  /** @returns {number} */
  function three() {
    return 3;
  }
  /** @returns {number} */
  function half() {
    return 0.5;
  }
  /** @returns {boolean} */
  function yes() {
    return true;
  }
  let tally = 0;
  /** @param {number} n2 */
  function count(n2) {
    tally = (tally + n2) | 0;
  }
  /**
   * @param {number} a
   * @param {number} x2
   * @returns {number}
   */
  function times(a, x2) {
    return a * x2;
  }
  /**
   * @param {string} k
   * @param {number} v
   * @returns {number}
   */
  function keyed(k, v) {
    return Math.imul(v, 10);
  }
  let notes = "";
  /**
   * @param {string} k2
   * @param {number} v2
   */
  function note(k2, v2) {
    notes = `${notes}${k2}${v2}`;
  }
  /** @type {readonly number[]} */
  const floats = Object.freeze([0.5, 1.5, 2.0]);
  {
    const length = ns.length;
    let i = 0;
    while (i < length) {
      const item = listedGet(/** @type {number[]} */ (ns), i);
      i = (i + 1) | 0;
      count(item);
    }
  }
  mappedForEach(named, note);
  /** @type {readonly number[]} */
  const scaled = scaleAll(floats, doubleIt);
  /**
   * @param {string} s
   * @returns {number}
   */
  function fn10(s) {
    if (s === "c") {
      return 1;
    } else {
      return 2;
    }
  }
  /** @type {readonly number[]} */
  const sizes = sizeAll(Object.freeze(["ab", "c"]), fn10);
  /** @type {readonly string[]} */
  const names = nameAll(Object.freeze([1, 2]), (n3) => `n${n3}`);
  /** @type {readonly number[]} */
  const halves = halveAll(Object.freeze([1, 3]), (n4) => n4 * 0.5);
  console.log(`primitive ${float64ToString(listedGet(/** @type {number[]} */ (scaled), 2))} ${listedGet(/** @type {number[]} */ (sizes), 0)} ${listedGet(/** @type {string[]} */ (names), 1)} ${float64ToString(listedGet(/** @type {number[]} */ (halves), 1))} ${mapTwice(incr, 3)} ${float64ToString(mapTwice(doubleIt, 1.5))} ${applyTo(incr, 1)} ${wide(2n).toString()}`);
  console.log(`primitive ${listedFilter(/** @type {number[]} */ (floats), tiny).length} ${three()} ${float64ToString(half())} ${yes()} ${tally} ${float64ToString(listedReduceFrom(/** @type {number[]} */ (floats), 1.0, times))} ${listedGet(/** @type {number[]} */ (mappedToListWith(named, keyed)), 1)} ${notes}`);
  /** @type {readonly ((arg0: number) => number)[]} */
  const scalers = Object.freeze([doubleIt, scaler(3.0)]);
  /** @type {((arg0: number) => boolean) | null} */
  const maybeTiny = tiny;
  /** @type {(arg0: number) => boolean} */
  const tinyAgain = orNever(maybeTiny);
  /** @type {readonly number[]} */
  const kept = listedFilter(/** @type {number[]} */ (floats), maybeTiny == null ? ((x3) => true) : maybeTiny);
  console.log(`held ${float64ToString(listedGet(/** @type {((arg0: number) => number)[]} */ (scalers), 1)(2.0))} ${float64ToString(listedGet(/** @type {number[]} */ (scaleAll(floats, listedGet(/** @type {((arg0: number) => number)[]} */ (scalers), 0))), 1))} ${bumpWith(1)} ${bumpWith(2, incr)} ${tinyAgain(0.5)} ${listedFilter(/** @type {number[]} */ (floats), tinyAgain).length} ${orNever(null)(0.5)} ${kept.length}`);
  /** @type {readonly ((arg0: number) => boolean)[]} */
  const checks = Object.freeze([maybeTiny == null ? ((x4) => true) : maybeTiny, tiny]);
  /** @type {readonly ((arg0: number) => number)[]} */
  const bumps = Object.freeze([((x5) => (x5 + 1) | 0)]);
  console.log(`listed ${listedGet(/** @type {((arg0: number) => boolean)[]} */ (checks), 0)(0.5)} ${listedFilter(/** @type {number[]} */ (floats), listedGet(/** @type {((arg0: number) => boolean)[]} */ (checks), 1)).length} ${listedGet(/** @type {((arg0: number) => number)[]} */ (bumps), 0)(2)}`);
}

/**
 * @template T
 * @param {(arg0: T) => T} f
 * @param {T} x
 * @returns {T}
 */
function applied(f, x) {
  return f(x);
}

/**
 * @param {((arg0: number) => boolean) | null} p
 * @returns {boolean}
 */
function tinyOrNot(p) {
  if (p != null) {
    return p(0.5);
  } else {
    return false;
  }
}

function retally() {
  tallyNow = new Tally(2);
}

/** @returns {Tally} */
function nextTally() {
  tallies = (tallies + 1) | 0;
  return new Tally(Math.imul(tallies, 10));
}

/** @returns {string} */
function boundLocal() {
  let t = new Tally(3);
  /** @type {Counter} */
  let t$0;
  {
    const receiver = t;
    t$0 = () => receiver.get();
  }
  const g = t$0;
  t = new Tally(4);
  return `${g()} ${t.get()}`;
}

/**
 * @param {number} n
 * @returns {number}
 */
function factorialOf(n) {
  if (n <= 1) {
    return 1;
  } else {
    return Math.imul(n, factorialOf((n - 1) | 0));
  }
}

/**
 * @param {number} x
 * @returns {number}
 */
export function halfOf(x) {
  return (x / 2) | 0;
}

/** @returns {number} */
function untypedLocal() {
  /**
   * @param {number} x
   * @returns {number}
   */
  function thrice(x) {
    return Math.imul(x, 3);
  }
  /**
   * @param {number} n
   * @returns {number}
   */
  function countDown(n) {
    if (n <= 0) {
      return 0;
    } else {
      return (countDown((n - 1) | 0) + 2) | 0;
    }
  }
  return (((thrice(2) + applyTo(thrice, 3)) | 0) + countDown(2)) | 0;
}

/** @returns {number} */
function solvedLocal() {
  /** @type {readonly number[]} */
  const doubled = listedMap(/** @type {number[]} */ (Object.freeze([1, 2, 3])), (n) => Math.imul(n, 2));
  return listedGet(/** @type {number[]} */ (doubled), 2);
}

/** @returns {string} */
function selfReferring() {
  const step = 2;
  /**
   * @param {number} n
   * @returns {boolean}
   */
  function evenly(n) {
    return n === 0 || (n > 0 && evenly((n - step) | 0));
  }
  /**
   * @param {number} n2
   * @returns {string}
   */
  function sizes(n2) {
    if (n2 <= 0) {
      return ".";
    } else {
      return `${n2}${sizes((n2 - 1) | 0)}`;
    }
  }
  /**
   * @param {number} x
   * @returns {number}
   */
  function passed(x) {
    if (x <= 1) {
      return x;
    } else {
      return applyTo(passed, (x - 2) | 0);
    }
  }
  return `${evenly(6)} ${evenly(3)} ${sizes(3)} ${passed(7)}`;
}

/**
 * @param {((arg0: number) => boolean) | null} maybe
 * @returns {IntCheck}
 */
function checkOf(maybe) {
  return maybe == null ? ((n) => n > 5) : maybe;
}

/**
 * @template T
 * @param {T} x
 * @returns {T}
 */
function same(x) {
  return x;
}

/**
 * @param {boolean} c
 * @returns {boolean}
 */
function pickedHere(c) {
  /** @type {IntCheck} */
  const held = c ? ((n) => n < 0) : ((n2) => n2 > 0);
  return held(-1);
}

/**
 * @param {number} n
 * @returns {number}
 */
function bumpedBy(n) {
  voided = (voided + n) | 0;
  return n;
}

/**
 * @param {Flip<number, string>} f
 * @returns {number}
 */
function flipped(f) {
  return f("abc");
}

/**
 * @template T
 * @param {Tagged<T>} t
 * @returns {number}
 */
function tagged(t) {
  return t(1);
}

/**
 * @template {Named} T
 * @param {Namer<T>} n
 * @param {T} x
 * @returns {string}
 */
function nameWith(n, x) {
  return `${n(x)}/${x.name}`;
}

function specialized() {
  /** @type {readonly bigint[]} */
  const longs = Object.freeze([1n, 2n, 3n]);
  /** @type {readonly number[]} */
  const halves = Object.freeze([0.5, 1.5]);
  /** @type {readonly number[]} */
  const counts = Object.freeze([3, 1, 2]);
  /** @type {Map<string, number>} */
  const byFloat = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("a", 1.5), pairConstructor("b", 2.5)])));
  /** @type {Map<string, bigint>} */
  const byLong = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("a", 1n)])));
  /** @type {Map<number, number>} */
  const byInt = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor(1, 2)])));
  /**
   * @param {number} a
   * @param {number} x
   * @returns {number}
   */
  function addD(a, x) {
    return a + x;
  }
  /**
   * @param {number} a2
   * @param {number} x2
   * @returns {number}
   */
  function addI(a2, x2) {
    return (a2 + x2) | 0;
  }
  /**
   * @param {bigint} a3
   * @param {bigint} x3
   * @returns {bigint}
   */
  function addL(a3, x3) {
    return clampInt64(a3 + x3);
  }
  /**
   * @param {bigint} a4
   * @param {bigint} b
   * @returns {number}
   */
  function downL(a4, b) {
    if (a4 < b) {
      return 1;
    } else if (a4 > b) {
      return -1;
    } else {
      return 0;
    }
  }
  console.log(`accumulated ${float64ToString(listedReduceFrom(/** @type {number[]} */ (halves), 1.0, addD))} ${listedReduceFrom(/** @type {number[]} */ (counts), 0, addI)} ${listedReduce(/** @type {bigint[]} */ (longs), addL).toString()} ${float64ToString(addD(1.0, 2.0))} ${addI(1, 2)} ${addL(1n, 2n).toString()} ${listedGet(/** @type {bigint[]} */ (listedSorted(/** @type {bigint[]} */ (longs), downL)), 0).toString()} ${downL(1n, 2n)}`);
  let sunk = "";
  /** @param {number} x4 */
  function sinkD(x4) {
    sunk = `${sunk} d${float64ToString(x4)}`;
  }
  /** @param {number} x5 */
  function sinkI(x5) {
    sunk = `${sunk} i${x5}`;
  }
  /** @param {bigint} x6 */
  function sinkL(x6) {
    sunk = `${sunk} l${x6.toString()}`;
  }
  /**
   * @param {string} k
   * @param {number} v
   */
  function seeD(k, v) {
    sunk = `${sunk} ${k}${float64ToString(v)}`;
  }
  /**
   * @param {number} k2
   * @param {number} v2
   */
  function seeI(k2, v2) {
    sunk = `${sunk} ${k2}:${v2}`;
  }
  /**
   * @param {string} k3
   * @param {bigint} v3
   */
  function seeL(k3, v3) {
    sunk = `${sunk} ${k3}${v3.toString()}`;
  }
  {
    const length = halves.length;
    let i = 0;
    while (i < length) {
      const item = listedGet(/** @type {number[]} */ (halves), i);
      i = (i + 1) | 0;
      sinkD(item);
    }
  }
  {
    const length = counts.length;
    let i = 0;
    while (i < length) {
      const item = listedGet(/** @type {number[]} */ (counts), i);
      i = (i + 1) | 0;
      sinkI(item);
    }
  }
  {
    const length = longs.length;
    let i = 0;
    while (i < length) {
      const item = listedGet(/** @type {bigint[]} */ (longs), i);
      i = (i + 1) | 0;
      sinkL(item);
    }
  }
  mappedForEach(byFloat, seeD);
  mappedForEach(byInt, seeI);
  mappedForEach(byLong, seeL);
  sinkD(9.5);
  sinkI(9);
  sinkL(9n);
  seeD("z", 0.5);
  seeI(7, 8);
  seeL("y", 4n);
  console.log(`consumed${sunk}`);
  /**
   * @param {number} k4
   * @param {number} v4
   * @returns {number}
   */
  function mixD(k4, v4) {
    return k4 * v4;
  }
  /**
   * @param {number} k5
   * @param {number} v5
   * @returns {number}
   */
  function mixI(k5, v5) {
    return (k5 + v5) | 0;
  }
  /**
   * @param {bigint} k6
   * @param {bigint} v6
   * @returns {bigint}
   */
  function mixL(k6, v6) {
    return clampInt64(k6 - v6);
  }
  /**
   * @param {string} k7
   * @param {number} v7
   * @returns {number}
   */
  function toD(k7, v7) {
    return v7 * 2.0;
  }
  /**
   * @param {string} k8
   * @param {bigint} v8
   * @returns {number}
   */
  function toI(k8, v8) {
    return 7;
  }
  /**
   * @param {string} k9
   * @param {bigint} v9
   * @returns {bigint}
   */
  function toL(k9, v9) {
    return clampInt64(v9 + 1n);
  }
  console.log(`entries ${float64ToString(mixD(2.0, 1.5))} ${mixI(1, 2)} ${mixL(5n, 2n).toString()} ${listedGet(/** @type {number[]} */ (mappedToListWith(byInt, mixI)), 0)} ${float64ToString(listedGet(/** @type {number[]} */ (mappedToListWith(byFloat, toD)), 1))} ${listedGet(/** @type {number[]} */ (mappedToListWith(byLong, toI)), 0)} ${listedGet(/** @type {bigint[]} */ (mappedToListWith(byLong, toL)), 0).toString()} ${float64ToString(toD("k", 1.0))} ${toI("k", 1n)} ${toL("k", 1n).toString()}`);
  /**
   * @param {number} x7
   * @returns {number}
   */
  function mDD(x7) {
    return x7 * 2.0;
  }
  /**
   * @param {number} x8
   * @returns {number}
   */
  function mDI(x8) {
    if (cmpFloat64(x8, 1.0) > 0) {
      return 1;
    } else {
      return 0;
    }
  }
  /**
   * @param {number} x9
   * @returns {bigint}
   */
  function mDL(x9) {
    return 2n;
  }
  /**
   * @param {number} x10
   * @returns {number}
   */
  function mID(x10) {
    return x10 * 0.25;
  }
  /**
   * @param {number} x11
   * @returns {number}
   */
  function mII(x11) {
    return Math.imul(x11, 10);
  }
  /**
   * @param {number} x12
   * @returns {bigint}
   */
  function mIL(x12) {
    return BigInt(x12);
  }
  /**
   * @param {bigint} x13
   * @returns {number}
   */
  function mLD(x13) {
    return 0.25;
  }
  /**
   * @param {bigint} x14
   * @returns {number}
   */
  function mLI(x14) {
    return 4;
  }
  /**
   * @param {bigint} x15
   * @returns {bigint}
   */
  function mLL(x15) {
    return clampInt64(x15 * 3n);
  }
  /**
   * @param {number} x16
   * @returns {string}
   */
  function mDO(x16) {
    return `d${float64ToString(x16)}`;
  }
  /**
   * @param {number} x17
   * @returns {string}
   */
  function mIO(x17) {
    return `i${x17}`;
  }
  /**
   * @param {bigint} x18
   * @returns {string}
   */
  function mLO(x18) {
    return `l${x18.toString()}`;
  }
  /**
   * @param {string} s
   * @returns {number}
   */
  function mOD(s) {
    return 1.0;
  }
  /**
   * @param {string} s2
   * @returns {number}
   */
  function mOI(s2) {
    return 5;
  }
  /**
   * @param {string} s3
   * @returns {bigint}
   */
  function mOL(s3) {
    return 9n;
  }
  console.log(`mapped ${float64ToString(listedGet(/** @type {number[]} */ (listedMap(/** @type {number[]} */ (halves), mDD)), 1))} ${listedGet(/** @type {number[]} */ (listedMap(/** @type {number[]} */ (halves), mDI)), 1)} ${listedGet(/** @type {bigint[]} */ (listedMap(/** @type {number[]} */ (halves), mDL)), 0).toString()} ${float64ToString(listedGet(/** @type {number[]} */ (listedMap(/** @type {number[]} */ (counts), mID)), 0))} ${listedGet(/** @type {number[]} */ (listedMap(/** @type {number[]} */ (counts), mII)), 1)} ${listedGet(/** @type {bigint[]} */ (listedMap(/** @type {number[]} */ (counts), mIL)), 2).toString()} ${float64ToString(listedGet(/** @type {number[]} */ (listedMap(/** @type {bigint[]} */ (longs), mLD)), 0))} ${listedGet(/** @type {number[]} */ (listedMap(/** @type {bigint[]} */ (longs), mLI)), 0)} ${listedGet(/** @type {bigint[]} */ (listedMap(/** @type {bigint[]} */ (longs), mLL)), 2).toString()}`);
  console.log(`mapped ${listedGet(/** @type {string[]} */ (listedMap(/** @type {number[]} */ (halves), mDO)), 0)} ${listedGet(/** @type {string[]} */ (listedMap(/** @type {number[]} */ (counts), mIO)), 0)} ${listedGet(/** @type {string[]} */ (listedMap(/** @type {bigint[]} */ (longs), mLO)), 0)} ${float64ToString(listedGet(/** @type {number[]} */ (listedMap(/** @type {string[]} */ (Object.freeze(["s"])), mOD)), 0))} ${listedGet(/** @type {number[]} */ (listedMap(/** @type {string[]} */ (Object.freeze(["s"])), mOI)), 0)} ${listedGet(/** @type {bigint[]} */ (listedMap(/** @type {string[]} */ (Object.freeze(["s"])), mOL)), 0).toString()}`);
  console.log(`mapped ${float64ToString(mDD(1.0))} ${mDI(0.5)} ${mDL(0.5).toString()} ${float64ToString(mID(2))} ${mII(2)} ${mIL(2).toString()} ${float64ToString(mLD(1n))} ${mLI(1n)} ${mLL(2n).toString()} ${mDO(1.5)} ${mIO(2)} ${mLO(3n)} ${float64ToString(mOD("s"))} ${mOI("s")} ${mOL("s").toString()}`);
  /**
   * @param {number} x19
   * @returns {boolean}
   */
  function pD(x19) {
    return cmpFloat64(x19, 1.0) < 0;
  }
  /**
   * @param {number} x20
   * @returns {boolean}
   */
  function pI(x20) {
    return x20 > 1;
  }
  /**
   * @param {bigint} n
   * @returns {boolean}
   */
  function pL(n) {
    return n > 1n;
  }
  /** @returns {boolean} */
  function sB() {
    return true;
  }
  /** @returns {number} */
  function sD() {
    return 0.5;
  }
  /** @returns {number} */
  function sI() {
    return 3;
  }
  /** @returns {bigint} */
  function sL() {
    return 7n;
  }
  /** @type {((arg0: bigint) => boolean) | null} */
  const maybeL = pL;
  /** @type {((arg0: bigint) => boolean) | null} */
  const noL = null;
  console.log(`tested ${listedFilter(/** @type {number[]} */ (halves), pD).length} ${listedFilter(/** @type {number[]} */ (counts), pI).length} ${listedFilter(/** @type {bigint[]} */ (longs), pL).length} ${pD(0.5)} ${pI(1)} ${pL(2n)} ${sB()} ${float64ToString(sD())} ${sI()} ${sL().toString()} ${listedFilter(/** @type {bigint[]} */ (longs), maybeL == null ? ((n2) => true) : maybeL).length} ${listedFilter(/** @type {bigint[]} */ (longs), noL == null ? ((n3) => true) : noL).length}`);
}

/**
 * @callback Counter
 * @returns {number}
 */

/**
 * @callback IntOp
 * @param {number} x
 * @returns {number}
 */

class Scaler extends type() {
  /**
   * @param {number} x
   * @returns {number}
   */
  static triple(x) {
    return Math.imul(x, 3);
  }
}

class Button extends type() {
  /** @type {string} */
  #label;
  /** @type {Counter} */
  #onPress;

  /**
   * @param {{ label: string, onPress: Counter }} props
   * @returns {Button}
   */
  static new(props) {
    return new Button(props.label, props.onPress);
  }

  /**
   * @param {string} label
   * @param {Counter} onPress
   */
  constructor(label, onPress) {
    super();
    this.#label = label;
    this.#onPress = onPress;
  }

  /** @returns {string} */
  get label() {
    return this.#label;
  }

  /** @returns {Counter} */
  get onPress() {
    return this.#onPress;
  }

  /** @returns {string} */
  press() {
    return `${this.#label} ${this.#onPress()}`;
  }
}

class Countdown extends type() {
  /** @type {number} */
  #left;

  /** @param {number} left */
  constructor(left) {
    super();
    this.#left = left;
  }

  /** @returns {number} */
  get left() {
    return this.#left;
  }

  /** @param {number} value */
  set left(value) {
    this.#left = value;
  }

  /** @returns {Counter} */
  stepper() {
    const self = this;
    /**
     * @param {number} n
     * @returns {number}
     */
    function down(n) {
      if (n <= 0) {
        return self.#left;
      } else {
        self.#left = (self.#left - 1) | 0;
        return down((n - 1) | 0);
      }
    }
    return () => down(2);
  }
}

class Gate extends type() {
  /** @type {IntOp | null} */
  #check;

  constructor() {
    super();
    this.#check = null;
  }

  /** @returns {IntOp | null} */
  get check() {
    return this.#check;
  }

  /** @param {IntOp | null} value */
  set check(value) {
    this.#check = value;
  }

  /**
   * @param {number} n
   * @returns {boolean}
   */
  allows(n) {
    const c = this.#check;
    if (c == null) {
      return true;
    } else {
      return c(n) > 0;
    }
  }

  /**
   * @param {number} n
   * @returns {number}
   */
  passed(n) {
    const c = this.#check;
    if (c != null) {
      return c(n);
    } else {
      return n;
    }
  }
}

/**
 * @callback Step
 * @param {number} n
 * @returns {number}
 */

/**
 * @template A
 * @template B
 * @callback Mapping
 * @param {A} a
 * @returns {B}
 */

/**
 * @callback IntOrder
 * @param {number} a
 * @param {number} b
 * @returns {number}
 */

/**
 * @callback MaybeInt
 * @param {number} n
 * @returns {number | null}
 */

/**
 * @callback Pred
 * @param {number} x
 * @returns {boolean}
 */

class Tally extends type() {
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

  /** @returns {number} */
  get() {
    return this.#n;
  }
}

/**
 * @callback IntCheck
 * @param {number} n
 * @returns {boolean}
 */

class Climber extends type() {
  /** @type {number} */
  #limit;

  /** @param {number} limit */
  constructor(limit) {
    super();
    this.#limit = limit;
  }

  /** @returns {number} */
  get limit() {
    return this.#limit;
  }

  /**
   * @param {number} x
   * @returns {number}
   */
  scaled(x) {
    return Math.imul(x, this.#limit);
  }

  /** @returns {string} */
  evens() {
    const self = this;
    /**
     * @param {number} n
     * @returns {number}
     */
    function descend(n) {
      if (n <= self.#limit) {
        return 0;
      } else {
        return (descend((n - 2) | 0) + 1) | 0;
      }
    }
    return `${descend(10)} ${listedJoin(/** @type {number[]} */ (listedMap(/** @type {number[]} */ (Object.freeze([5, 7])), descend)), ",", (n2) => n2.toString())}`;
  }

  /**
   * @param {number} from_
   * @returns {number}
   */
  odds(from_) {
    const self = this;
    /**
     * @param {number} n
     * @returns {number}
     */
    function ascend(n) {
      if (n >= self.#limit) {
        return n;
      } else {
        return ascend((n + 2) | 0);
      }
    }
    return ascend(from_);
  }

  /**
   * @param {number} k
   * @returns {number}
   */
  ping(k) {
    const self = this;
    /**
     * @param {number} j
     * @returns {number}
     */
    function pinged(j) {
      if (j <= 0) {
        return self.#limit;
      } else {
        return ponged((j - 1) | 0);
      }
    }
    /**
     * @param {number} j2
     * @returns {number}
     */
    function ponged(j2) {
      return (pinged((j2 - 1) | 0) + listedGet(/** @type {number[]} */ (listedMap(/** @type {number[]} */ (Object.freeze([1])), (x) => self.scaled(x))), 0)) | 0;
    }
    return pinged(k);
  }
}

class Named extends type() {
  /** @type {string} */
  name = /** @type {any} */ (undefined);
}

class Dog extends type(Named) {
  /** @type {string} */
  #name;

  /** @param {string} name */
  constructor(name) {
    super();
    this.#name = name;
  }

  /** @returns {string} */
  get name() {
    return this.#name;
  }
}

/**
 * @template A
 * @template B
 * @callback Flip
 * @param {B} b
 * @returns {A}
 */

/**
 * @template T
 * @callback Tagged
 * @param {number} x
 * @returns {number}
 */

/**
 * @template {Named} T
 * @callback Namer
 * @param {T} x
 * @returns {string}
 */

class TagBox extends type() {
  /**
   * @template T
   * @param {Tagged<T>} t
   * @returns {number}
   */
  run(t) {
    return t(2);
  }
}

const counter = makeCounter(10);
counter();
console.log(`count ${counter()}`);
const other = makeCounter(0);
console.log(`other ${other()} count ${counter()}`);
const addTwo = twice(addOne);
console.log(`twice ${addTwo(5)} ${applyTo(addOne, 1)}`);
console.log(`triple ${applyTo(Scaler.triple, 4)} ${twice(Scaler.triple)(2)}`);
/** @type {readonly number[]} */
const ns = Object.freeze([5, 2, 8, 1, 4]);
/** @type {readonly number[]} */
const doubled = listedMap(/** @type {number[]} */ (ns), (n) => Math.imul(n, 2));
/** @type {readonly number[]} */
const big = listedFilter(/** @type {number[]} */ (doubled), (n) => n > 4);
console.log(listedJoin(/** @type {number[]} */ (big), ", ", (n) => n.toString()));
/** @type {readonly number[]} */
const order = listedSorted(/** @type {number[]} */ (ns), (a, b) => (a - b) | 0);
console.log(listedJoin(/** @type {number[]} */ (order), " ", (n) => n.toString()));
let total = 0;
{
  const length = ns.length;
  let i2 = 0;
  while (i2 < length) {
    const n = listedGet(/** @type {number[]} */ (ns), i2);
    i2 = (i2 + 1) | 0;
    total = (total + n) | 0;
  }
}
console.log(`total ${total}`);
const button = new Button("hits", makeCounter(0));
button.press();
console.log(button.press());
/** @type {Counter[]} */
const makers = [];
{
  let i = 0;
  while (i < 3) {
    const k = Math.imul(i, 10);
    makers.push(() => k);
    i = (i + 1) | 0;
  }
}
console.log(listedJoin(makers, " ", (c) => c().toString()));

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn8(doAwait) {
  /** @type {Counter[]} */
  const fs = [];
  {
    let i = 0;
    while (i < 3) {
      const j = Math.imul(i, 10);
      fs.push(() => j);
      yield;
      fs.push(() => (j + 1) | 0);
      i = (i + 1) | 0;
    }
  }
  console.log(listedJoin(fs, " ", (c) => c().toString()));
  yield;
}

drive(5, adaptAwaiter(fn8));
console.log(`sum ${sumFrom(ns, 4)} doubles ${doubles("bookkeeper")}`);
console.log(`climb ${climb(0)} ${climb(1)}`);
const even = parity(10);
const esc = escaping(4);
esc();
const step = new Countdown(9).stepper();
step();
console.log(`escaped ${even(4)} ${even(3)} ${esc()} ${step()}`);
const gate = new Gate();
console.log(`gate ${gate.allows(0)} ${gate.passed(4)}`);
gate.check = (x) => (x - 1) | 0;
console.log(`gate ${gate.allows(1)} ${gate.allows(2)} ${gate.passed(4)}`);
const none = gate.allows(0) ? 3 : null;
console.log(`${stringIsPalindrome("step on no pets")} ${stringIsPalindrome("steps")}`);
console.log(`${intOrZero(none)} ${listFirstOr(Object.freeze([4, 5]), 0)} ${listFirstOr(Object.freeze(["x"]), "-")}`);
console.log(`${stringPadded("ab", 2)} ${stringPadded("ab", 1, "*")}`);
console.log(`${gate.passed(4)} ${gatePassed(gate, "gate")}`);
/** @type {readonly string[]} */
const tags = listedMap(/** @type {number[]} */ (ns), (n) => `<${n}>`);
const digits = listedReduceFrom(/** @type {number[]} */ (ns), "", (s, n) => `${s}${n}`);
/** @type {Map<string, number>} */
const named = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("a", 1), pairConstructor("b", 2)])));
/** @type {readonly string[]} */
const entries = mappedToListWith(named, (k, v) => `${k}=${v}`);
console.log(`${listedGet(/** @type {string[]} */ (tags), 0)}${listedGet(/** @type {string[]} */ (tags), 4)} ${digits} ${listedJoin(/** @type {string[]} */ (entries), ",", (e) => e)}`);
const hashed = listFirstThrough(Object.freeze([3]), (n) => `#${n}`);
const bumped = listFirstThrough(Object.freeze([3]), (n) => (n + 1) | 0);
console.log(`${hashed} ${bumped} ${listFirstOr(Object.freeze([4, 5]), 0)}`);
const viaStep = addTwo;
const backToOp = viaStep;
const stepRef = addOne;
/** @type {Mapping<number, number>} */
const mapping = stepRef;
/** @type {Mapping<number, number>} */
const explicit = viaStep;
console.log(`converted ${viaStep(1)} ${backToOp(2)} ${applyTo(stepRef, 4)} ${mapping(5)} ${explicit(6)}`);
/** @type {readonly number[]} */
const odd = kept(ns, (n) => modIntInt(n, 2) === 1);
/** @type {readonly number[]} */
const down = ordered(ns, (a, b) => (b - a) | 0);
const sum = summed(ns, (a, n) => (a + n) | 0);
/** @type {readonly string[]} */
const pairs = shown(named, (k, v) => `${k}${v}`);
/** @type {(arg0: number, arg1: number) => number} */
const reversed = backwards;
const viaOrder = reversed;
/** @type {readonly number[]} */
const back = ordered(ns, viaOrder);
/** @type {IntOp} */
const widened = (x) => orZero(x);
/** @type {MaybeInt} */
const maybeRef = (n) => addOne(n);
/** @type {MaybeInt} */
let t$1;
{
  const f = widened;
  t$1 = (n) => f(n);
}
const maybeVal = t$1;
let seen = "";

/**
 * @param {string} k
 * @param {number} v
 */
function fn23(k, v) {
  seen = seen + k;
}

visited(named, fn23);
console.log(`roles ${listedJoin(/** @type {number[]} */ (odd), ",", (n) => n.toString())} ${listedGet(/** @type {number[]} */ (down), 0)} ${sum} ${listedJoin(/** @type {string[]} */ (pairs), ",", (e) => e)} ${seen} ${viaOrder(1, 2)} ${listedGet(/** @type {number[]} */ (back), 0)}`);
console.log(`adapted ${orZero(4)} ${orLess(maybeRef, 1)} ${orLess(maybeVal, 2)}`);
primitiveRoles();
/** @type {Pred} */
const positive = (x) => x > 0;
/** @type {IntOp} */
const doubler = (x) => Math.imul(x, 2);
let consumed = 0;

/** @param {number} n */
function fn28(n) {
  consumed = (consumed + n) | 0;
}

/** @type {(arg0: number) => void} */
const consume = fn28;
const maybeDouble = positive(1) ? doubler : null;
if (maybeDouble != null) {
  console.log(`module ${positive(2)} ${doubler(3)} ${maybeDouble(4)} ${maybeDouble(5)}`);
}
consume(1);
consume(2);
/** @type {(arg0: number) => string} */
const shownAs = (n) => `n${n}`;
/** @type {(arg0: number) => number} */
const plusOne = addOne;
/** @type {(arg0: number, arg1: number) => number} */
const cmp = (a, b) => (a - b) | 0;
console.log(`applied ${positive(-1)} ${doubler(6)} ${consumed} ${shownAs(7)} ${applied(plusOne, 8)} ${plusOne(9)} ${cmp(1, 2)} ${tinyOrNot((x) => cmpFloat64(x, 1.0) < 0)}`);
let tallyNow = new Tally(1);
/** @type {Counter} */
let t$2;
{
  const receiver = tallyNow;
  t$2 = () => receiver.get();
}
const boundEarly = t$2;
let tallies = 0;
/** @type {Counter} */
let t$3;
{
  const receiver2 = nextTally();
  t$3 = () => receiver2.get();
}
const fromNext = t$3;
retally();
console.log(`bound ${boundEarly()} ${tallyNow.get()} ${boundLocal()} ${tallies} ${fromNext()} ${fromNext()} ${tallies}`);
const earlyFactorial = factorialOf(5);
console.log(`declared ${earlyFactorial} ${halfOf(9)} ${applyTo(halfOf, 7)} ${twice(factorialOf)(3)} ${untypedLocal()}`);
/** @type {readonly string[]} */
const solvedShown = listedMap(/** @type {number[]} */ (Object.freeze([1, 22])), (n) => n.toString());
/** @type {readonly string[]} */
const marked = listedMap(/** @type {number[]} */ (Object.freeze([3, 4])), (x) => `${x}!`);
console.log(`solved ${listedGet(/** @type {string[]} */ (solvedShown), 1)} ${solvedLocal()} ${listedGet(/** @type {string[]} */ (marked), 0)}`);
/** @type {(arg0: number) => boolean} */
const selfCalled = (n) => n <= 0 || !selfCalled((n - 1) | 0);
/** @type {(arg0: number) => boolean} */
const oddAtTop = (n) => n !== 0 && evenAtTop((n - 1) | 0);
/** @type {(arg0: number) => boolean} */
const evenAtTop = (n) => n === 0 || oddAtTop((n - 1) | 0);
console.log(`itself ${selfCalled(4)} ${selfCalled(3)} ${evenAtTop(4)} ${oddAtTop(3)} ${selfReferring()}`);
/** @type {IntCheck} */
const picked = checkOf(null)(6) ? ((n) => n < 0) : ((n) => n > 0);
const sameLiteral = same(/** @type {IntOp} */ ((x) => (x + 2) | 0));
const sameRef = same(addOne);
console.log(`branches ${checkOf(null)(6)} ${checkOf(selfCalled)(3)} ${picked(-1)} ${sameLiteral(1)} ${sameRef(1)} ${pickedHere(false)}`);
const climber = new Climber(3);
console.log(`this ${climber.evens()} ${climber.odds(1)} ${climber.ping(3)}`);
let voided = 0;

/** @param {number} n */
function fn42(n) {
  voided = (voided + n) | 0;
}

/** @type {(arg0: number) => void} */
const pureLast = fn42;

/** @param {string} s */
function fn43(s) {
}

/** @type {(arg0: string) => void} */
const compared = fn43;

/**
 * @param {string} k
 * @param {number} v
 */
function fn44(k, v) {
}

/** @type {(arg0: string, arg1: number) => void} */
const emptyKey = fn44;

/** @param {number} n */
function fn45(n) {
  bumpedBy(n);
}

/** @type {(arg0: number) => void} */
const calledLast = fn45;

/** @param {number} n */
function fn46(n) {
  if (n > 0) {
    bumpedBy(n);
  }
}

/** @type {(arg0: number) => void} */
const shortCut = fn46;

/** @param {number} n */
function fn47(n) {
  if (n > 0) {
    bumpedBy(n);
  }
}

/** @type {(arg0: number) => void} */
const branchedLast = fn47;
pureLast(1);
compared("x");
emptyKey("", 1);
calledLast(10);
shortCut(-1);
shortCut(100);
branchedLast(1000);
{
  /** @type {readonly number[]} */
  const list = Object.freeze([1, 2]);
  const length2 = list.length;
  let i3 = 0;
  while (i3 < length2) {
    const n2 = listedGet(/** @type {number[]} */ (list), i3);
    i3 = (i3 + 1) | 0;
  }
}
{
  /** @type {readonly number[]} */
  const list2 = Object.freeze([20000, 0]);
  const length3 = list2.length;
  let i4 = 0;
  while (i4 < length3) {
    const n3 = listedGet(/** @type {number[]} */ (list2), i4);
    i4 = (i4 + 1) | 0;
    bumpedBy(n3);
  }
}
console.log(`voided ${voided}`);
const anyPositive = positive;
/** @type {readonly unknown[]} */
const mixed = Object.freeze([positive, 1, "two", doubler]);
/** @type {Map<string, unknown>} */
const anyMap = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("p", anyPositive)])));
const maybeAny = maybeDouble;
const maybeInt = positive(2) ? 3 : null;
const maybeAnyInt = maybeInt;
console.log(`any ${mixed.length} ${anyMap.size} ${maybeAny != null} ${maybeAnyInt != null}`);

/**
 * @param {string} s
 * @returns {number}
 */
function fn48(s) {
  if (s === "abc") {
    return 3;
  } else {
    return 0;
  }
}

/** @type {Flip<number, string>} */
const flip = fn48;
/** @type {Tagged<boolean>} */
const tag = (x) => (x + 1) | 0;
/** @type {Namer<Dog>} */
const namer = (d) => `<${d.name}>`;
/** @type {Flip<string, number>} */
const shownInt = (i) => i.toString();
console.log(`shapes ${flipped(flip)} ${tagged(tag)} ${tagged((x) => Math.imul(x, 5))} ${new TagBox().run(tag)} ${nameWith(namer, new Dog("rex"))} ${shownInt(5)}`);
specialized();
