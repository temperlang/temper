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
  mappedGetOr,
  mappedToList,
  pairConstructor,
  type,
} from "@temperlang/core";
import { CodePoints, Match, RegexNode } from "@temperlang/std/regex";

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

/**
 * @param {Wrapped} w
 * @param {Hook} cb
 * @returns {string}
 */
function keptWrapped(w, cb) {
  cb();
  return w.s;
}

/**
 * @param {Map<string, string>} m
 * @param {Hook} cb
 * @returns {string}
 */
function keptMapped(m, cb) {
  cb();
  return mappedGetOr(m, "a", "none");
}

/**
 * @param {number} n
 * @param {Hook} cb
 * @returns {number}
 */
function keptCount(n, cb) {
  cb();
  return n;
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

/** @returns {string} */
function fromLocalReceiver() {
  let w = new Wrapped(showWords(words(2)));
  function fn() {
    w = new Wrapped("y");
  }
  return w.read(fn);
}

/**
 * @param {string} s
 * @returns {Hook}
 */
function hookOf(s) {
  function fn() {
    function fn2() {
    }
    hook = fn2;
    hooked = s;
  }
  return fn;
}

/**
 * @param {string} s
 * @returns {Hook}
 */
function pressOf(s) {
  function fn() {
    function fn2() {
    }
    holder.onPress = fn2;
    pressed = s;
  }
  return fn;
}

/** @returns {string} */
function fromNested() {
  let mine = showWords(words(2));
  /** @returns {string} */
  function outer() {
    function fn2() {
      mine = "z";
    }
    return keptText(mine, fn2);
  }
  return outer();
}

/**
 * @callback Hook
 */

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

  /**
   * @param {Hook} cb
   * @returns {string}
   */
  read(cb) {
    cb();
    return this.#s;
  }
}

class Keeps extends type() {
  /** @type {(s: string, cb: Hook) => string} */
  keep = /** @type {any} */ (undefined);
}

class Keeper extends type(Keeps) {
  /**
   * @param {string} s
   * @param {Hook} cb
   * @returns {string}
   */
  keep(s, cb) {
    cb();
    return s;
  }

  /**
   * @param {string} s
   * @param {Hook} cb
   * @returns {string}
   */
  static kept(s, cb) {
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

class Outer extends type() {
  /** @type {Wrapped} */
  #inner;

  /** @param {Wrapped} inner */
  constructor(inner) {
    super();
    this.#inner = inner;
  }

  /** @returns {Wrapped} */
  get inner() {
    return this.#inner;
  }
}

class Holder extends type() {
  /** @type {Hook} */
  #onPress;

  /** @param {Hook} onPress */
  constructor(onPress) {
    super();
    this.#onPress = onPress;
  }

  /** @returns {Hook} */
  get onPress() {
    return this.#onPress;
  }

  /** @param {Hook} value */
  set onPress(value) {
    this.#onPress = value;
  }

  press() {
    this.#onPress();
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
let held = new Wrapped(showWords(words(2)));
let holding = new Outer(new Wrapped(showWords(words(2))));

function fn19() {
  held = new Wrapped("y");
}

const fromReceiver = held.read(fn19);

function fn20() {
  holding = new Outer(new Wrapped("y"));
}

const fromInner = holding.inner.read(fn20);

function fn21() {
}

/** @type {Hook} */
let hook = fn21;
let hooked = "none";
hook = hookOf(showWords(words(2)));
hook();

function fn22() {
}

const holder = new Holder(fn22);
let pressed = "none";
holder.onPress = pressOf(showWords(words(2)));
holder.press();
console.log(`receivers ${fromReceiver} ${fromInner} ${fromLocalReceiver()} ${hooked} ${pressed}`);
let wrappedToo = new Wrapped(showWords(words(2)));
/** @type {Map<string, string>} */
let mapped = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("a", showWords(words(2)))])));
let told = showWords(words(2));
let toldStatic = showWords(words(2));
let chained = new Outer(new Wrapped(showWords(words(2))));
let count = 1;
const keeps = new Keeper();

function fn23() {
  wrappedToo = new Wrapped("y");
}

const fromObject = keptWrapped(wrappedToo, fn23);

function fn24() {
  mapped = mapConstructor(/** @type {any} */ (Object.freeze([])));
}

const fromMap = keptMapped(mapped, fn24);

function fn25() {
  told = "z";
}

const fromInterface = keeps.keep(told, fn25);

function fn26() {
  toldStatic = "z";
}

const fromStatic = Keeper.kept(toldStatic, fn26);

function fn27() {
  chained = new Outer(new Wrapped("y"));
}

const fromChain = keptText(chained.inner.s, fn27);

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn28(doAwait) {
  let g = showWords(words(2));
  function fn29() {
    g = "z";
  }
  const got = keptText(g, fn29);
  {
    let i = 0;
    while (i < 1) {
      yield got;
      i = (i + 1) | 0;
    }
  }
}

const fromGenerator = stepped(generated(adaptAwaiter(fn28)));

function fn29() {
  count = 2;
}

const fromCount = keptCount(count, fn29);
let going = true;
let listed = showWords(words(2));
let replaced = showWords(words(2));
const letterW = /** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("w"))).compiled();
let t$0 = going;
if (t$0) {
  function fn30() {
    listed = "z";
  }
  t$0 = keptLength(Object.freeze([listed]), fn30) === 1;
}
const fromListItem = t$0;
/** @type {string} */
let t$1;
if (going) {
  /**
   * @param {Match} m
   * @returns {string}
   */
  function fn31(m) {
    replaced = "z";
    return "W";
  }
  t$1 = letterW.replace(replaced, fn31);
} else {
  t$1 = "none";
}
const fromRegex = t$1;
console.log(`more arguments ${fromObject} ${fromMap} ${fromInterface} ${fromStatic} ${fromChain} ${fromGenerator} ${fromNested()} ${fromCount} ${fromListItem} ${fromRegex}`);
/** @type {number[]} */
const t = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn32(a, z) {
  listBuilderSet(t, 0, 99);
  return (a - z) | 0;
}

listBuilderSort(t, fn32);
/** @type {number[]} */
const u = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn33(a, z) {
  const last = listBuilderRemoveLast(u);
  u.push((last + 10) | 0);
  return (a - z) | 0;
}

listBuilderSort(u, fn33);
console.log(`same length ${show(t)} ${show(u)}`);
/** @type {number[]} */
const s = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn34(a, z) {
  if (s.length < 40) {
    s.push(0);
  }
  return (a - z) | 0;
}

listBuilderSort(s, fn34);
console.log(`sorted ${s.length}`);
