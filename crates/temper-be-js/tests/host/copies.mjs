// Host code using the generated `modules` package's `@data` classes, for
// `functional.rs`'s `runs`: copies with some properties changed through
// `with(changes)`, a spread's host form (provisional, till host-facing
// names settle), which leave the originals as they were. A key left out
// or `undefined` keeps the property; `null` is passed on, as a spread's
// is, so it's null where the property can hold null, and gives the
// default of a defaulted one that can't, as `new` does. A generic class
// copies with its type argument, and a member the class names `with` is
// `with_`, as `with` is a reserved word. tsc checks it, strict, with the
// generated code.

import { Both, Spot, Tag } from "./modules/state.js";

const spot = new Spot(1, 2);
const moved = spot.with({ y: 5 });
const same = spot.with({});
console.log(`with ${moved.x} ${moved.y} ${spot.y} ${same.x}${same.y}`);

const tag = new Tag("t", 2);
const cleared = tag.with({ name: null });
const kept = tag.with({ name: undefined, size: 3 });
const reset = tag.with({ size: null });
console.log(
  `tag ${cleared.name} ${cleared.size} ${kept.name} ${kept.size} ` +
    `${reset.name} ${reset.size} ${tag.with_(1)}`,
);

/** @type {Both<string | null>} */
const both = new Both(null, "b");
const changed = both.with({ second: "c" });
console.log(`both ${changed.first} ${changed.second}`);
