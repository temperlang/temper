import {
  BrokenPromise,
  PromiseBuilder,
  adaptAwaiter,
  empty,
  panic,
  runAsync,
} from "@temperlang/core";

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn(doAwait) {
  try {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
    const b = new PromiseBuilder();
    b.complete("Completed synchronously");
    console.log(yield doAwait(b.promise));
  } catch (failure) {
    if (!(failure instanceof BrokenPromise)) throw failure;
    panic("panic", failure);
  }
  {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
    const b2 = new PromiseBuilder();
    b2.breakPromise();
    /** @type {string} */
    let t$0;
    try {
      t$0 = yield doAwait(b2.promise);
    } catch (e$) {
      if (!(e$ instanceof BrokenPromise)) throw e$;
      t$0 = "Broken synchronously";
    }
    console.log(t$0);
  }
  {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
    const b2 = new PromiseBuilder();
    b2.breakPromise();
    /** @type {string} */
    let t$1;
    try {
      t$1 = yield doAwait(b2.promise);
    } catch (e) {
      if (!(e instanceof BrokenPromise)) throw e;
      t$1 = `Caught ${/** @type {Error} */ (/** @type {unknown} */ (e)).message}`;
    }
    console.log(t$1);
  }
  {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
    const b2 = new PromiseBuilder();
    /**
     * @param {(p: Promise<unknown>) => void} doAwait_1
     * @returns {Generator<any>}
     */
    function* fn2(doAwait_1) {
      b2.breakPromise();
    }
    runAsync(adaptAwaiter(fn2));
    /** @type {string} */
    let t$2;
    try {
      t$2 = yield doAwait(b2.promise);
    } catch (e) {
      if (!(e instanceof BrokenPromise)) throw e;
      t$2 = `Caught ${/** @type {Error} */ (/** @type {unknown} */ (e)).message} later`;
    }
    console.log(t$2);
  }
  try {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
    const b3 = new PromiseBuilder();
    /**
     * @param {(p: Promise<unknown>) => void} doAwait_1
     * @returns {Generator<any>}
     */
    function* fn3(doAwait_1) {
      b3.complete("Completed asynchronously");
    }
    runAsync(adaptAwaiter(fn3));
    console.log(yield doAwait(b3.promise));
  } catch (failure2) {
    if (!(failure2 instanceof BrokenPromise)) throw failure2;
    panic("panic", failure2);
  }
  try {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
    const b4 = new PromiseBuilder();
    b4.complete("Worth doing twice");
    console.log(yield doAwait(b4.promise));
    console.log(yield doAwait(b4.promise));
  } catch (failure3) {
    if (!(failure3 instanceof BrokenPromise)) throw failure3;
    panic("panic", failure3);
  }
  try {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<{}>} */
    const a = new PromiseBuilder();
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<{}>} */
    const b5 = new PromiseBuilder();
    /**
     * @param {(p: Promise<unknown>) => void} doAwait_1
     * @returns {Generator<any>}
     */
    function* fn4(doAwait_1) {
      try {
        yield doAwait_1(b5.promise);
      } catch (failure5) {
        if (!(failure5 instanceof BrokenPromise)) throw failure5;
        panic("panic", failure5);
      }
      console.log("After");
      a.complete(empty());
    }
    runAsync(adaptAwaiter(fn4));
    /**
     * @param {(p: Promise<unknown>) => void} doAwait_1
     * @returns {Generator<any>}
     */
    function* fn5(doAwait_1) {
      console.log("Before");
      b5.complete(empty());
    }
    runAsync(adaptAwaiter(fn5));
    yield doAwait(a.promise);
  } catch (failure4) {
    if (!(failure4 instanceof BrokenPromise)) throw failure4;
    panic("panic", failure4);
  }
  try {
    console.log("What is your favourite colour?");
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
    const b6 = new PromiseBuilder();
    b6.complete("Blue");
    b6.complete("No, yell...");
    console.log(yield doAwait(b6.promise));
  } catch (e$) {
    if (!(e$ instanceof BrokenPromise)) throw e$;
  }
}

runAsync(adaptAwaiter(fn));
