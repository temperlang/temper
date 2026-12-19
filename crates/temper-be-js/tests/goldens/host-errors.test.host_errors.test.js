import {
  BrokenGenerator,
  CoreError,
  adaptAwaiter,
  dequeConstructor,
  dequeRemoveFirst,
  divIntInt,
  endTest,
  listBuilderAdd,
  listBuilderRemoveLast,
  listBuilderSet,
  listedGet,
  listedMap,
  listedReduce,
  modIntInt,
  namedErrors,
  requireInstanceOf,
  stringGet,
  stringToInt32,
  type,
  withCause,
} from "@temperlang/core";
import { it } from "node:test";
import { CodePoints, Match, Regex, RegexNode } from "@temperlang/std/regex";
import { Test } from "@temperlang/std/testing";

/**
 * @param {number} i
 * @returns {number}
 * @throws {Oops}
 */
function at(i) {
  if (i === 99) {
    throw new Oops();
  }
  return i;
}

/** @returns {number[]} */
function built() {
  /** @type {number[]} */
  const lb = [];
  lb.push(1);
  return lb;
}

/**
 * @param {readonly number[]} ls
 * @param {number} i
 * @returns {number}
 * @throws {Oops}
 */
function read(ls, i) {
  return listedGet(/** @type {number[]} */ (ls), at(i));
}

/**
 * @param {number[]} lb
 * @param {number} i
 * @returns {number}
 * @throws {Oops}
 */
function write(lb, i) {
  listBuilderSet(lb, at(i), 3);
  return lb.length;
}

/**
 * @param {number[]} lb
 * @param {number} i
 * @returns {number}
 * @throws {Oops}
 */
function insert(lb, i) {
  listBuilderAdd(lb, 2, at(i));
  return lb.length;
}

/**
 * @param {number[]} lb
 * @param {number} i
 * @returns {number}
 * @throws {Oops}
 */
function removeLast(lb, i) {
  at(i);
  return listBuilderRemoveLast(lb);
}

/**
 * @param {number[]} d
 * @param {number} i
 * @returns {number}
 * @throws {Oops}
 */
function removeFirst(d, i) {
  at(i);
  return dequeRemoveFirst(d);
}

/**
 * @param {readonly number[]} ls
 * @param {number} i
 * @returns {number}
 * @throws {Oops}
 */
function sum(ls, i) {
  at(i);
  return listedReduce(/** @type {number[]} */ (ls), (a, b) => (a + b) | 0);
}

/**
 * @param {string} s
 * @param {number} i
 * @returns {number}
 * @throws {Oops}
 */
function codeAt(s, i) {
  at(i);
  return stringGet(s, s.length);
}

/**
 * @param {number} i
 * @returns {string}
 * @throws {Oops}
 */
function replaced(i) {
  at(i);
  return new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("b")))).replace("abc", (match) => listedGet(/** @type {string[]} */ (Object.freeze(["x"])), i));
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {Oops}
 */
function divided(n) {
  at(n);
  return divIntInt(10, n);
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {Oops}
 */
function remainder(n) {
  at(n);
  return modIntInt(10, n);
}

/**
 * @param {() => Generator<number>} make
 * @returns {Generator<number>}
 */
function generated(make) {
  return make();
}

class Problem extends Error {}

namedErrors(Problem);

class Oops extends Problem {
  /** @returns {string} */
  get message() {
    return "oops";
  }
}

class Shape extends type() {}

class Square extends type(Shape) {
  /** @type {number} */
  #side;

  /** @param {number} side */
  constructor(side) {
    super();
    this.#side = side;
  }

  /** @returns {number} */
  get side() {
    return this.#side;
  }
}

class Circle extends type(Shape) {}

it("list read", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number} */
    let r;
    try {
      r = read(Object.freeze([1, 2]), 5);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("list read at the end", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {readonly number[]} */
    const ls = Object.freeze([1, 2]);
    /** @type {number} */
    let r;
    try {
      r = read(ls, ls.length);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("negative index", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number} */
    let r;
    try {
      r = read(built(), -1);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("set", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number} */
    let r;
    try {
      r = write(built(), 5);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("set at the end", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number[]} */
    const lb = built();
    /** @type {number} */
    let r;
    try {
      r = write(lb, lb.length);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("insert", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number} */
    let r;
    try {
      r = insert(built(), 5);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("insert past the end", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number[]} */
    const lb = built();
    /** @type {number} */
    let r;
    try {
      r = insert(lb, (lb.length + 1) | 0);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("insert at the end appends", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number[]} */
    const lb = built();
    /** @type {number} */
    let n;
    try {
      n = insert(lb, lb.length);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      n = -1;
    }
    test.assert(n === 2 && listedGet(lb, 1) === 2, () => "didn't append");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("remove last", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number} */
    let r;
    try {
      r = removeLast([], 0);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("remove first", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number} */
    let r;
    try {
      r = removeFirst(dequeConstructor(), 0);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("reduce", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number} */
    let r;
    try {
      r = sum(Object.freeze([]), 0);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("string read", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number} */
    let r;
    try {
      r = codeAt("ab", 0);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("replace callback", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {string} */
    let r;
    try {
      r = replaced(3);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = "";
    }
    test.assert(r !== "", () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("division by zero", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number} */
    let r;
    try {
      r = divided(0);
    } catch (e$) {
      if (!(e$ instanceof Oops)) throw e$;
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("division by zero in a generic call", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {readonly number[]} */
    let d;
    try {
      d = listedMap(/** @type {string[]} */ (Object.freeze(["0"])), (t) => divided(stringToInt32(t, null)));
    } catch (e$) {
      if (!(e$ instanceof Problem || e$ instanceof CoreError)) throw e$;
      d = Object.freeze([-1]);
    }
    test.assert(listedGet(/** @type {number[]} */ (d), 0) !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("remainder by zero", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {number} */
    let r;
    try {
      r = remainder(0);
    } catch (e) {
      if (!(e instanceof Oops)) throw e;
      console.log(`caught ${e.message}`);
      r = -1;
    }
    test.assert(r !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("failed cast", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {readonly Shape[]} */
    const shapes = Object.freeze([new Square(2), new Circle()]);
    /** @type {number} */
    let total;
    try {
      const side = requireInstanceOf(listedGet(/** @type {Shape[]} */ (shapes), 1), Square).side;
      total = (stringToInt32("2", null) + at(side)) | 0;
    } catch (e) {
      if (!(e instanceof CoreError || e instanceof Problem)) throw e;
      console.log(`caught ${e.message}`);
      total = -1;
    }
    test.assert(total !== -1, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("generator step", async function () {
  const test = new Test();
  let failure;
  try {
    /**
     * @param {(p: Promise<unknown>) => void} doAwait
     * @returns {Generator<any>}
     */
    function* fn(doAwait) {
      try {
        {
          /** @type {readonly number[]} */
          const ls = Object.freeze([1]);
          try {
            yield listedGet(/** @type {number[]} */ (ls), 0);
            yield listedGet(/** @type {number[]} */ (ls), 5);
            throw new Oops();
          } catch (e$) {
            if (!(e$ instanceof Oops)) throw e$;
            yield -1;
          }
          throw new Oops();
        }
      } catch (caught) {
        if (!(caught instanceof Oops)) throw caught;
        throw withCause(new BrokenGenerator(), caught);
      }
    }
    /** @type {Generator<number>} */
    const outOfBounds = generated(adaptAwaiter(fn));
    try {
      outOfBounds.next();
    } catch (e$) {
      if (!(e$ instanceof BrokenGenerator)) throw e$;
    }
    /** @type {IteratorResult<number, void> | null} */
    let r;
    try {
      r = outOfBounds.next();
    } catch (e) {
      if (!(e instanceof BrokenGenerator)) throw e;
      console.log(`caught ${/** @type {Error} */ (/** @type {unknown} */ (e)).message}`);
      r = null;
    }
    test.assert(r != null, () => "caught");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});
