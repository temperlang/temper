import {
  BrokenGenerator,
  CoreError,
  ParseError,
  adaptAwaiter,
  endTest,
  errorCause,
  listedGet,
  listedJoin,
  listedMap,
  panic,
  stringToInt32,
  withCause,
} from "@temperlang/core";
import { it } from "node:test";
import {
  Oops,
  OopsError,
  hostFails,
  hostFailsTest,
} from "../host_error_tests.internal.js";
import { Test } from "@temperlang/std/testing";

/**
 * @param {() => number} f
 * @returns {number}
 */
function specific(f) {
  try {
    return f();
  } catch (e$) {
    if (!(e$ instanceof Oops)) throw e$;
    return -1;
  }
}

/**
 * @param {string} text
 * @returns {number}
 * @throws {ParseError}
 */
function parsed(text) {
  const n = stringToInt32(text, null);
  /** @type {number} */
  let h;
  try {
    h = hostFails(1);
  } catch (failure) {
    if (!(failure instanceof Oops)) throw failure;
    h = panic("panic", failure);
  }
  return (n + h) | 0;
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {Oops}
 */
function checked(n) {
  if (n > 1) {
    throw new Oops();
  }
  return n;
}

/**
 * @param {readonly string[]} texts
 * @returns {string}
 */
function counted(texts) {
  /** @type {readonly number[]} */
  let counts;
  try {
    counts = listedMap(/** @type {string[]} */ (texts), (t) => checked(stringToInt32(t, null)));
  } catch (e$) {
    if (!(e$ instanceof OopsError || e$ instanceof CoreError)) throw e$;
    counts = Object.freeze([]);
  }
  return `[${listedJoin(/** @type {number[]} */ (counts), ",", (n) => n.toString())}]`;
}

/**
 * @param {() => Generator<number>} make
 * @returns {Generator<number>}
 */
function generated(make) {
  return make();
}

/**
 * @param {boolean} host
 * @returns {Generator<number>}
 */
function steps(host) {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    try {
      {
        try {
          yield 0;
          if (host) {
            hostFails(1);
          }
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
  return generated(adaptAwaiter(fn));
}

/**
 * @param {Generator<number>} g
 * @returns {string}
 */
function stepped(g) {
  try {
    g.next();
  } catch (e$) {
    if (!(e$ instanceof BrokenGenerator)) throw e$;
  }
  let failed = false;
  /** @type {BrokenGenerator | null} */
  let caught = null;
  try {
    g.next();
  } catch (failure) {
    if (!(failure instanceof BrokenGenerator)) throw failure;
    caught = failure;
    failed = true;
  }
  if (failed) {
    {
      const e = /** @type {BrokenGenerator} */ (caught);
      const t$1 = /** @type {Error} */ (/** @type {unknown} */ (e)).message;
      /** @type {boolean} */
      let t$0;
      {
        const it_ = errorCause(/** @type {Error} */ (/** @type {unknown} */ (e)));
        t$0 = it_ != null && it_ instanceof Oops;
      }
      return `${t$1}, caused by an Oops: ${t$0}`;
    }
  }
  return "no error";
}

it("host errors are panics", async function () {
  const test = new Test();
  let failure_1;
  try {
    function fn() {
      /** @type {number} */
      let r;
      try {
        r = hostFails(1);
      } catch (e$) {
        if (!(e$ instanceof Oops)) throw e$;
        r = -1;
      }
      test.assert(r !== -1, () => "expected r != -1");
    }
    test.assertPanics(fn, "host error 1");
    function fn3() {
      /** @type {number} */
      let r;
      try {
        r = hostFails(2);
      } catch (e$) {
        if (!(e$ instanceof Oops)) throw e$;
        r = -1;
      }
      test.assert(r !== -1, () => "expected r != -1");
    }
    test.assertPanics(fn3, "host error 2");
    function fn4() {
      /** @type {number} */
      let r;
      try {
        r = hostFails(3);
      } catch (e$) {
        if (!(e$ instanceof Oops)) throw e$;
        r = -1;
      }
      test.assert(r !== -1, () => "expected r != -1");
    }
    test.assertPanics(fn4, "host error 3");
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("host test failure is no panic", async function () {
  const test = new Test();
  let failure_1;
  try {
    function fn() {
      hostFailsTest();
    }
    test.assertPanics(fn);
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("declared type handler", async function () {
  const test = new Test();
  let failure_1;
  try {
    const h = specific(() => hostFails(1));
    test.assert(h !== -1, () => "caught");
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("parse error handler", async function () {
  const test = new Test();
  let failure_1;
  try {
    /** @type {number} */
    let v;
    try {
      v = parsed("1");
    } catch (e$) {
      if (!(e$ instanceof ParseError)) throw e$;
      v = -1;
    }
    test.assert(v !== -1, () => "caught");
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("several libraries handler", async function () {
  const test = new Test();
  let failure_1;
  try {
    /** @type {number} */
    let j;
    try {
      j = (stringToInt32("2", null) + hostFails(1)) | 0;
    } catch (e) {
      if (!(e instanceof CoreError || e instanceof OopsError)) throw e;
      console.log(`caught ${e.message}`);
      j = -1;
    }
    test.assert(j !== -1, () => "caught");
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("generic call handler", async function () {
  const test = new Test();
  let failure_1;
  try {
    const all = `${counted(Object.freeze(["0", "1"]))} ${counted(Object.freeze(["0", "x"]))} ${counted(Object.freeze(["0", "9"]))}`;
    test.assert(all === "[0,1] [] []", () => all);
    /** @type {readonly number[]} */
    let h;
    try {
      h = listedMap(/** @type {string[]} */ (Object.freeze(["0"])), (t) => (stringToInt32(t, null) + hostFails(1)) | 0);
    } catch (e$) {
      if (!(e$ instanceof OopsError || e$ instanceof CoreError)) throw e$;
      h = Object.freeze([-1]);
    }
    test.assert(listedGet(/** @type {number[]} */ (h), 0) !== -1, () => "caught");
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("generator step", async function () {
  const test = new Test();
  let failure_1;
  try {
    const ours = stepped(steps(false));
    const want = "broken generator, caused by an Oops: true";
    test.assert(ours === want, () => ours);
    const theirs = stepped(steps(true));
    test.assert(theirs === "", () => `caught: ${theirs}`);
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});
