import {
  adaptAwaiter,
  listBuilderAddAll,
  listBuilderClear,
  listBuilderRemoveLast,
  listBuilderSet,
  listBuilderSort,
  listBuilderSplice,
  listBuilderToList,
  listedFilter,
  listedGet,
  listedJoin,
  listedMap,
  listedReduce,
  listedReduceFrom,
  listedReduceFromIndex,
  mapConstructor,
  mappedToList,
  pairConstructor,
  type,
} from "@temperlang/core";

/**
 * @param {readonly number[]} ls
 * @returns {string}
 */
function show(ls) {
  return listedJoin(/** @type {number[]} */ (ls), ",", (n) => n.toString());
}

/**
 * @param {number} n
 * @returns {string[]}
 */
function words(n) {
  /** @type {string[]} */
  const w = [];
  {
    let i = 0;
    while (i < n) {
      w.push(`w${i}`);
      i = (i + 1) | 0;
    }
  }
  return w;
}

/**
 * @param {readonly string[]} ls
 * @returns {string}
 */
function showWords(ls) {
  return listedJoin(/** @type {string[]} */ (ls), ",", (s) => s);
}

/**
 * @template {readonly number[]} L
 * @param {L} ls
 * @returns {number}
 */
function total(ls) {
  return listedReduceFrom(/** @type {number[]} */ (/** @type {unknown} */ (ls)), 0, (sum, n) => (sum + n) | 0);
}

/**
 * @template {Map<string, number>} M
 * @param {M} m
 * @returns {number}
 */
function totalValues(m) {
  return listedReduceFrom(/** @type {import("@temperlang/core/pair.js").Pair<string, number>[]} */ (mappedToList(m)), 0, (sum, e) => (sum + e.value) | 0);
}

/**
 * @template T
 * @param {() => Generator<T>} make
 * @returns {Generator<T>}
 */
function generated(make) {
  return make();
}

/** @returns {Generator<string>} */
function fresh() {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    {
      let i = 0;
      while (i < 1) {
        yield showWords(words(1));
        i = (i + 1) | 0;
      }
    }
  }
  return generated(adaptAwaiter(fn));
}

/**
 * @param {Generator<string>} g
 * @returns {string}
 */
function stepped(g) {
  /** @type {string[]} */
  const got = [];
  /** @type {IteratorResult<string, void>} */
  const r = g.next();
  if (!r.done) {
    got.push(/** @type {IteratorYieldResult<string>} */ (/** @type {unknown} */ (r)).value);
  }
  if (!got.length) {
    return "done";
  } else {
    return listedGet(got, 0);
  }
}

/**
 * @param {string} s
 * @param {Hook} cb
 * @returns {string}
 */
function keptText(s, cb) {
  cb();
  return s;
}

/**
 * @param {readonly string[]} ls
 * @param {Hook} cb
 * @returns {number}
 */
function keptLength(ls, cb) {
  cb();
  return ls.length;
}

/** @returns {string} */
function fromLocal() {
  let mine = showWords(words(2));
  function fn() {
    mine = "p";
  }
  const a = keptText(mine, fn);
  function fn2() {
    mine = "q";
  }
  const b = new Keeper().keep(mine, fn2);
  function fn3() {
    mine = "r";
  }
  const c = new Kept(mine, fn3);
  return `${a} ${b} ${c.s} ${mine}`;
}

/**
 * @callback Hook
 */

class Keeper extends type() {
  /**
   * @param {string} s
   * @param {Hook} cb
   * @returns {string}
   */
  keep(s, cb) {
    cb();
    return s;
  }
}

class Kept extends type() {
  /** @type {string} */
  #s;

  /**
   * @param {{ s: string, cb: Hook }} props
   * @returns {Kept}
   */
  static new(props) {
    return new Kept(props.s, props.cb);
  }

  /**
   * @param {string} s
   * @param {Hook} cb
   */
  constructor(s, cb) {
    super();
    cb();
    this.#s = s;
  }

  /** @returns {string} */
  get s() {
    return this.#s;
  }
}

class Wrapped extends type() {
  /** @type {string} */
  #s;

  /** @param {string} s */
  constructor(s) {
    super();
    this.#s = s;
  }

  /** @returns {string} */
  get s() {
    return this.#s;
  }
}

/** @type {number[]} */
const b = Object.freeze([1, 2]).slice();
listBuilderAddAll(b, /** @type {number[]} */ (b));
/** @type {number[]} */
const c = Object.freeze([1, 2]).slice();
listBuilderAddAll(c, /** @type {number[]} */ (c), 1);
/** @type {number[]} */
const d = Object.freeze([1, 2, 3]).slice();
/** @type {readonly number[]} */
const removed = listBuilderSplice(d, 1, 1, d);
console.log(`self ${show(b)} ${show(c)} ${show(d)} ${show(removed)}`);
/** @type {number[]} */
const e = Object.freeze([1, 2]).slice();
/** @type {readonly number[]} */
const kept = listedFilter(e, (n) => n > 0);
e.push(3);
console.log(`filter ${show(kept)} ${show(e)}`);
/** @type {number[]} */
const f = Object.freeze([3, 1, 2]).slice();
let peeks = 0;

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn2(a, z) {
  peeks = (peeks + f.length) | 0;
  return (a - z) | 0;
}

listBuilderSort(f, fn2);
console.log(`peeking ${show(f)}`);
/** @type {number[]} */
const g = Object.freeze([1, 2]).slice();

/**
 * @param {number} sum
 * @param {number} n
 * @returns {number}
 */
function fn3(sum, n) {
  if (g.length < 4) {
    g.push(9);
  }
  return (Math.imul(sum, 10) + n) | 0;
}

const grown = listedReduceFrom(/** @type {number[]} */ (g), 0, fn3);
console.log(`reduceFrom growing ${grown}`);
/** @type {string[]} */
const w = words(3);

/**
 * @param {string} s
 * @returns {string}
 */
function fn4(s) {
  if (w.length > 1) {
    listBuilderRemoveLast(w);
  }
  return s;
}

/** @type {readonly string[]} */
const shrunk = listedMap(/** @type {string[]} */ (w), fn4);
console.log(`map shrinking ${showWords(shrunk)}`);
/** @type {string[]} */
const v = words(3);

/**
 * @param {string} acc
 * @param {string} s
 * @returns {string}
 */
function fn5(acc, s) {
  if (v.length > 1) {
    listBuilderRemoveLast(v);
  }
  return acc + s;
}

const all = listedReduce(v, fn5);
console.log(`reduce shrinking ${all}`);
/** @type {number[]} */
const h = Object.freeze([1, 2]).slice();

/**
 * @param {number} n
 * @returns {boolean}
 */
function fn6(n) {
  if (h.length < 4) {
    h.push(9);
  }
  return true;
}

/** @type {readonly number[]} */
const filtered = listedFilter(h, fn6);
console.log(`filter growing ${show(filtered)}`);
/** @type {number[]} */
const j = Object.freeze([1, 2]).slice();

/**
 * @param {number} n
 * @returns {string}
 */
function fn7(n) {
  if (j.length < 4) {
    j.push(9);
  }
  return n.toString();
}

const joined = listedJoin(j, ",", fn7);
console.log(`join growing ${joined}`);
/** @type {number[]} */
const k = Object.freeze([1, 2, 3]).slice();

/**
 * @param {number} n
 * @returns {number}
 */
function fn8(n) {
  if (n === 1) {
    listBuilderSet(k, 1, 7);
  }
  return n;
}

/** @type {readonly number[]} */
const seen = listedMap(/** @type {number[]} */ (k), fn8);
console.log(`map setting ${show(seen)}`);
/** @type {number[]} */
const r = Object.freeze([1, 2, 3, 4]).slice();

/**
 * @param {number} sum
 * @param {number} n
 * @returns {number}
 */
function fn9(sum, n) {
  listBuilderRemoveLast(r);
  return (Math.imul(sum, 10) + n) | 0;
}

const fromIndex = listedReduceFromIndex(/** @type {number[]} */ (r), 0, 1, fn9);
console.log(`reduceFromIndex shrinking ${fromIndex}`);
/** @type {string[]} */
const x = words(4);

/**
 * @param {string} s
 * @returns {string}
 */
function fn10(s) {
  if (s === "w1") {
    listBuilderSplice(x, 0, 1, null);
  }
  return s;
}

/** @type {readonly string[]} */
const skipping = listedMap(/** @type {string[]} */ (x), fn10);
console.log(`map removing before ${showWords(skipping)} ${showWords(x)}`);
/** @type {string[]} */
const y = words(3);

/**
 * @param {string} s
 * @returns {string}
 */
function fn11(s) {
  listBuilderClear(y);
  return s;
}

/** @type {readonly string[]} */
const cleared = listedMap(/** @type {string[]} */ (y), fn11);
console.log(`map clearing ${showWords(cleared)} ${y.length}`);
/** @type {string[]} */
const z = words(3);

/**
 * @param {string} s
 * @returns {boolean}
 */
function fn12(s) {
  if (z.length > 1) {
    listBuilderRemoveLast(z);
  }
  return true;
}

/** @type {readonly string[]} */
const fewer = listedFilter(z, fn12);
console.log(`filter shrinking ${showWords(fewer)}`);
/** @type {string[]} */
const jw = words(2);

/**
 * @param {string} s
 * @returns {string}
 */
function fn13(s) {
  if (jw.length < 4) {
    jw.push(`x${jw.length}`);
  }
  return s;
}

const joinedWords = listedJoin(jw, ",", fn13);
console.log(`join growing words ${joinedWords}`);
/** @type {number[]} */
const nest = Object.freeze([1, 2]).slice();

/**
 * @param {number} n
 * @returns {string}
 */
function fn14(n) {
  /**
   * @param {number} m
   * @returns {string}
   */
  function fn15(m) {
    if (nest.length < 5) {
      nest.push(Math.imul(m, 10));
    }
    return m.toString();
  }
  return listedJoin(nest, "", fn15);
}

/** @type {readonly string[]} */
const outer = listedMap(/** @type {number[]} */ (nest), fn14);
console.log(`nested ${showWords(outer)} ${show(nest)}`);
/** @type {Map<string, number>} */
const counts = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("a", 1), pairConstructor("b", 2)])));
console.log(`type parameters ${total(Object.freeze([1, 2, 3]))} ${totalValues(counts)}`);
/** @type {Generator<string>} */
let current = fresh();

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn15(doAwait) {
  {
    let i = 0;
    while (i < 2) {
      if (i === 1) {
        current = fresh();
      } else {
        yield "first";
      }
      i = (i + 1) | 0;
    }
  }
}

current = generated(adaptAwaiter(fn15));
const firstStep = stepped(current);
const lastStep = stepped(current);
console.log(`generator reassigning ${firstStep} ${lastStep} ${stepped(current)}`);
let spoken = showWords(words(3));
/** @type {readonly string[]} */
let spokenList = listBuilderToList(words(3));
let wrapped = new Wrapped(showWords(words(2)));

function fn16() {
  spoken = "x";
}

const fromModule = keptText(spoken, fn16);

function fn17() {
  spokenList = Object.freeze([]);
}

const fromModuleList = keptLength(spokenList, fn17);

function fn18() {
  wrapped = new Wrapped("y");
}

const fromField = keptText(wrapped.s, fn18);
console.log(`arguments ${fromModule} ${fromModuleList} ${fromField} ${fromLocal()} ${spoken}`);
/** @type {number[]} */
const t = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn19(a, z) {
  listBuilderSet(t, 0, 99);
  return (a - z) | 0;
}

listBuilderSort(t, fn19);
/** @type {number[]} */
const u = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn20(a, z) {
  const last = listBuilderRemoveLast(u);
  u.push((last + 10) | 0);
  return (a - z) | 0;
}

listBuilderSort(u, fn20);
console.log(`same length ${show(t)} ${show(u)}`);
/** @type {number[]} */
const s = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn21(a, z) {
  if (s.length < 40) {
    s.push(0);
  }
  return (a - z) | 0;
}

listBuilderSort(s, fn21);
console.log(`sorted ${s.length}`);
