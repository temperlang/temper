// Host classes that implement `ports.temper.md`'s interfaces by extending
// them, for `functional.rs`'s `runs`: an interface itself, one that
// inherits its members, or several through `type(A, B)`. tsc checks it,
// strict, with the generated code; `extends.ts` has what only TypeScript
// tells.

import { type } from "@temperlang/core";
import { Buffered, Combiner, Port, Twice, isPort, use } from "./ports/index.js";

/** @param {() => unknown} f */
const message = (f) => {
  try {
    return f();
  } catch (e) {
    return e instanceof Error ? `${e.name}: ${e.message}` : e;
  }
};

// A property is a field, or anything else that isn't one to TypeScript.
class Serial extends Port {
  name = "serial";
  /** @param {number} count */
  read(count) {
    return count;
  }
}
const serial = new Serial();
console.log(`extends ${use(serial)} ${isPort(serial)} ${serial instanceof Port}`);
console.log(`own ${Object.keys(serial)}`);

class Getter extends Port {
  // @ts-expect-error: TypeScript takes no accessor for a property.
  get name() {
    return "getter";
  }
  /** @param {number} count */
  read(count) {
    return count;
  }
}
console.log(`accessor ${use(new Getter())}`);

class Incomplete extends Port {
  name = "incomplete";
}
console.log(`missing ${message(() => use(new Incomplete()))}`);

// Inherited members, and a default through two interfaces.
class Buffer extends Buffered {
  name = "buffer";
  flushed = 0;
  /** @param {number} count */
  read(count) {
    return count * 10;
  }
  flush() {
    this.flushed++;
  }
}
const buffer = new Buffer();
buffer.flush();
console.log(`inherits ${use(buffer)} ${isPort(buffer)} ${buffer.flushed}`);

// `Twice` only declares `readTwice`, so `Port`'s body wins in any order.
class First extends type(Twice, Port) {
  name = "first";
  /** @param {number} count */
  read(count) {
    return count;
  }
}
class Last extends type(Port, Twice) {
  name = "last";
  /** @param {number} count */
  read(count) {
    return count;
  }
}
for (const port of [new First(), new Last()]) {
  console.log(`both ${use(/** @type {any} */ (port))} ${port instanceof Twice}`);
}

// A default forwarded with its optional argument, and without it.
console.log(`optional ${new Combiner().combine(2, 3)} ${new Combiner().combine(2)}`);
