import { PromiseBuilder, adaptAwaiter, runAsync } from "@temperlang/core";

/** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
const once = new PromiseBuilder();
once.complete("same");
/** @type {import("@temperlang/core/async.js").PromiseBuilder<string>} */
const later = new PromiseBuilder();

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn(doAwait) {
  {
    let i = 0;
    while (i < 2) {
      const s = yield doAwait(once.promise);
      console.log(`${s} ${i}`);
      i = (i + 1) | 0;
    }
  }
  let j = 0;
  while (j < 2) {
    const s = yield doAwait(later.promise);
    console.log(`${s} ${j}`);
    j = (j + 1) | 0;
  }
  const t = yield doAwait(once.promise);
  console.log(`${t} after the loops`);
}

runAsync(adaptAwaiter(fn));
later.complete("later");
