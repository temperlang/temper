// Host code using the generated `async-turns` package the standard way,
// for `functional.rs`'s `runs`: it prints a line per check, which the
// test compares with what it expects; it uses `nullable-generics` too.
// tsc checks it, strict, with the generated code. JS can't block, so
// there's no blocking check.

// Its top-level code logs, and starts its `async` blocks.
import { collatz, fibonacci, guarded, later, passing, ticks } from "./async-turns/index.js";
import { type } from "@temperlang/core";

// `await` takes a generated promise; the module's blocks have run by then.
/** @type {number} */
const value = await later(1);
console.log(`await ${value}`);

// `for…of` steps a generator. Its callback's type, a library's fun
// interface, is a JSDoc `@callback` of its name, which tsc checks.
/** @type {number[]} */
const seen = [];
/** @type {import("./async-turns/index.js").Tick} */
const each = (i) => { seen.push(i); };
for (const _ of ticks(3, each)) {
  // Each step reports through the callback.
}
console.log(`for…of ${seen.join(",")}`);

// A core role name is a plain function type, which an arrow fits.
console.log(`passing ${passing([1, 2, 3], (i) => i > 1).join(",")}`);

// An `orelse` around a callback that may bubble also catches what the
// host's function throws, as its own failure (RFC 667's F10
// `host-function-types`).
const failed = guarded(() => { throw new Error("host"); }, 2);
console.log(`guarded ${guarded((n) => n * 3, 2)} ${failed}`);

// A generator stepped again after a failed step is done.
const g = ticks(3, (i) => {
  if (i === 1) {
    throw new Error("boom");
  }
});
g.next();
try {
  g.next();
} catch {
  console.log("failed step");
}
console.log(`then done ${g.next().done}`);

// `for…of` takes a lazy generator's values, and stops early.
/** @type {number[]} */
const fib = [];
for (const n of fibonacci()) {
  if (fib.length === 8) {
    break;
  }
  fib.push(n);
}
console.log(`fibonacci ${fib.join(",")}`);
console.log(`collatz ${[...collatz(7)].join(",")}`);

// `nullable-generics`, as every backend's host test uses it
// (`host_nullables_expected` in the testkit): a nullable is `| null`, and
// a function a plain function, a `@fun` interface's a JSDoc `@callback`.
// Its top-level code logs, here, as it's imported here.
const ng = await import("../nullable-generics/nullable-generics/index.js");
/** @param {readonly unknown[]} ls */
const shown = (ls) => ls.map((x) => x ?? "null").join(",");

// A host's arrays with nulls, and an array of them read back.
/** @type {(number | null)[]} */
const ints = [null, 2];
console.log(
  `lists ${ng.pick(1, ints)} ${ng.pick("b", ["a", null])} ${ng.compact(ints).length} ` +
    `${shown(new ng.Box(4).all())} ${shown(new ng.Box("s").all())}`,
);

// A host's array, which `fill` adds a null to.
/** @type {(number | null)[]} */
const built = [1];
ng.fill(built);
console.log(`builder ${shown(built)}`);

// A host's `Map` with a null, and a pair's read back.
const pair = ng.pairUp(1, "x");
console.log(`maps ${ng.total(new Map([["a", null], ["b", 3]]))} ${pair.key} ${pair.value}`);

// A generic function type's `T?` is `T | null`, given and got.
/** @param {number} i */
const doubleSmall = (i) => (i > 2 ? null : i * 2);
console.log(
  `generic ${ng.tryMap(3, doubleSmall)} ${ng.tryMap(2, doubleSmall)} ` +
    `${ng.maker(7, true)(1)} ${shown([ng.maker(7, false)(1)])}`,
);

// A `@fun` interface's own `Int?` is `number | null` too, as a core
// role's is.
/** @type {import("../nullable-generics/nullable-generics/index.js").IntMaybe} */
const halve = (i) => (i % 2 === 0 ? i / 2 : null);
console.log(
  `callbacks ${ng.applyOr(4, halve)} ${ng.applyOr(3, halve)} ${ng.mapIntOr(6, halve)} ${ng.mapIntOr(5, halve)}`,
);

// A nullable function value is a function or null.
const made = ng.makeMaybe(1);
console.log(
  `nullable functions ${ng.callOr(null, 8)} ${ng.callOr(halve, 8)} ${ng.callOr(halve, 5)} ` +
    `${made?.(6)} ${ng.makeMaybe(0) === null}`,
);

// Arrays of callbacks, a `@fun` interface's own and a generic one's.
/** @type {import("../nullable-generics/nullable-generics/index.js").Mixed<string>[]} */
const mixers = [(s) => (s === null ? null : 1)];
console.log(
  `callback lists ${ng.applyAll(4, [halve, () => null])} ` +
    `${ng.applyMixed("a", mixers)} ${ng.applyMixed(null, mixers)}`,
);

// A host's implementation of an interface with a `T?` in a type
// argument, a class extending `type` of it, as generated classes do.
class HostPile extends type(ng.Pile) {
  /** @returns {readonly (number | null)[]} */
  all() {
    return [1, null];
  }
}
console.log(`pile ${ng.present(new HostPile())}`);

// A nullable formal's values are `V | null`: null or a value, never a
// nested option. A `Cell<String?>` is a `Cell<string>`, whose `null`
// is cast, as generated code's is, else TypeScript binds `V` to `null`.
/** @type {string | null} */
const either = ng.eitherOr(null, "b");
/** @type {string | null} */
const neither = ng.eitherOr(null, null);
/** @type {import("../nullable-generics/nullable-generics/index.js").Cell<string>} */
const cell = new ng.Cell(/** @type {string | null} */ (null));
/** @type {string | null} */
const wasHeld = cell.held;
cell.held = "c";
console.log(
  `nullable formals ${either} ${ng.eitherOr("a", "b")} ${shown([neither, wasHeld])} ${cell.held}`,
);

// A host's array may hold null where Temper says `Int`, so checks of its
// items stay.
const holey = /** @type {number[]} */ (/** @type {unknown} */ ([null, 2]));
console.log(`checks ${ng.firstIsNull(holey)} ${ng.anyNull(holey)}`);

// Generated code reads `undefined` as null: as no function, and as a
// callback's result.
const missing = /** @type {any} */ (undefined);
console.log(`undefined ${ng.callOr(missing, 8)} ${ng.applyOr(3, () => missing)}`);
