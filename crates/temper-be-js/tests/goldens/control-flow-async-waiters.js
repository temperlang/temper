import { PromiseBuilder, adaptAwaiter, runAsync } from "@temperlang/core";

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn(doAwait) {
  {
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
    const b = new PromiseBuilder();
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
    const firstDone = new PromiseBuilder();
    /** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
    const secondDone = new PromiseBuilder();
    /**
     * @param {(p: Promise<unknown>) => void} doAwait_1
     * @returns {Generator<any>}
     */
    function* fn2(doAwait_1) {
      const v = yield doAwait_1(b.promise);
      firstDone.complete(v);
    }
    runAsync(adaptAwaiter(fn2));
    /**
     * @param {(p: Promise<unknown>) => void} doAwait_1
     * @returns {Generator<any>}
     */
    function* fn3(doAwait_1) {
      const v = yield doAwait_1(b.promise);
      secondDone.complete(v);
    }
    runAsync(adaptAwaiter(fn3));
    /**
     * @param {(p: Promise<unknown>) => void} doAwait_1
     * @returns {Generator<any>}
     */
    function* fn4(doAwait_1) {
      b.complete(7);
    }
    runAsync(adaptAwaiter(fn4));
    const first = yield doAwait(firstDone.promise);
    const second = yield doAwait(secondDone.promise);
    console.log(`after complete: first got ${first}, second got ${second}`);
  }
}

runAsync(adaptAwaiter(fn));
