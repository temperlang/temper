/**
 * Runs `f` in a later turn, after what's queued as microtasks, as
 * `setTimeout` does, but without its wait: Node clamps that to a
 * millisecond, Windows's clock may make it 15, and browsers clamp nested
 * ones to 4, which each `async` block would pay. Hosts
 * without `setImmediate`, browsers, have a message channel.
 * @type {(f: () => void) => void}
 */
const nextTurn = (() => {
  if (typeof setImmediate === "function") {
    return (/** @type {() => void} */ f) => { setImmediate(f); };
  }
  if (typeof MessageChannel === "function") {
    /** @type {(() => void)[]} */
    const turns = [];
    const channel = new MessageChannel();
    channel.port1.onmessage = () => { turns.shift()?.(); };
    return (/** @type {() => void} */ f) => {
      turns.push(f);
      channel.port2.postMessage(null);
    };
  }
  return (/** @type {() => void} */ f) => { setTimeout(f); };
})();

/**
 * @param generatorFactory {() => Generator<unknown>}
 */
export const runAsync = (generatorFactory) => {
  let generator = generatorFactory();
  nextTurn(() => { generator.next() });
}

/**
 * Adapts a generator that takes an extra doAwait function.
 * This allows adapting `await p` to `yield doAwait(p)`.
 *
 * @template T
 * @template {Array} A The argument list
 * @param generatorFactory {(doAsync: ((p: Promise<unknown>) => void), ...rest: A) => Generator<T>}
 * @returns {(...A) => Generator<T>}
 */
export const adaptAwaiter = (generatorFactory) => {
  return (...args) => {
    /**
     * @template R
     * @param {Promise<R>} p
     */
    const doAwait = (p) => {
      p.then(
        (result) => { generator.next(result) },
        (error) => { generator.throw(error) },
      );
    };

    /** @type {Generator<T>} */
    const generator = generatorFactory(doAwait, ...args);

    return generator;
  }
}

/**
 * @template R
 */
export class PromiseBuilder {
  /** @type {Promise<R>} */
  promise;
  /** @type {(value: (PromiseLike<R> | R)) => void} */
  resolve;
  /** @type {(reason?: any) => void} */
  reject;

  constructor() {
    this.promise = new Promise(
      (resolve, reject) => {
        this.resolve = resolve;
        this.reject = reject;
      }
    );
    // A Temper program may break a promise before any block awaits it,
    // for example from top-level code while the awaiting block waits for
    // its turn in `runAsync`. Node treats a rejection that has no
    // handler when the microtask queue drains as fatal. This handler marks
    // the promise as handled; an `await` attached later still sees the
    // rejection through its own `then`.
    this.promise.catch(() => {});
  }

  /** @param {R} value */
  complete(value) {
    this.resolve(value)
  }

  /** @param {any} [reason] */
  breakPromise(reason) {
    this.reject(reason);
  }
}

// We might customize this in the future, but actual global console works today.
export const globalConsole = console;
