import {
  PromiseBuilder,
  adaptAwaiter,
  empty,
  runAsync,
} from "@temperlang/core";

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn(doAwait) {
  {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
    const b = new PromiseBuilder();
    b.complete("Completed synchronously");
    console.log(yield doAwait(b.promise));
  }
  {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
    const b = new PromiseBuilder();
    /**
     * @param {(p: Promise<unknown>) => void} doAwait_1
     * @returns {Generator<any>}
     */
    function* fn2(doAwait_1) {
      b.complete("Completed asynchronously");
    }
    runAsync(adaptAwaiter(fn2));
    console.log(yield doAwait(b.promise));
  }
  {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
    const b = new PromiseBuilder();
    b.complete("Worth doing twice");
    console.log(yield doAwait(b.promise));
    console.log(yield doAwait(b.promise));
  }
  {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<{}>} */
    const a = new PromiseBuilder();
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<{}>} */
    const b = new PromiseBuilder();
    /**
     * @param {(p: Promise<unknown>) => void} doAwait_1
     * @returns {Generator<any>}
     */
    function* fn2(doAwait_1) {
      yield doAwait_1(b.promise);
      console.log("After");
      a.complete(empty());
    }
    runAsync(adaptAwaiter(fn2));
    /**
     * @param {(p: Promise<unknown>) => void} doAwait_1
     * @returns {Generator<any>}
     */
    function* fn3(doAwait_1) {
      console.log("Before");
      b.complete(empty());
    }
    runAsync(adaptAwaiter(fn3));
    yield doAwait(a.promise);
  }
  {
    console.log("What is your favourite colour?");
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
    const b = new PromiseBuilder();
    b.complete("Blue");
    b.complete("No, yell...");
    console.log(yield doAwait(b.promise));
  }
}

runAsync(adaptAwaiter(fn));
