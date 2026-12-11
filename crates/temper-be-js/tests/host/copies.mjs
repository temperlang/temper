// Host code using the generated `modules` package's `@data` class `Spot`,
// for `functional.rs`'s `runs`: a copy with some properties changed
// through `with(changes)`, a spread's host form (provisional, till
// host-facing names settle), which leaves the original as it was. tsc
// checks it, strict, with the generated code.

import { Spot } from "./modules/state.js";

const spot = new Spot(1, 2);
const moved = spot.with({ y: 5 });
const same = spot.with({});
console.log(`with ${moved.x} ${moved.y} ${spot.y} ${same.x}${same.y}`);
