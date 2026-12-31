// What TypeScript makes of host classes that implement `ports.temper.md`'s
// interfaces, for `functional.rs`'s `runs`, which only checks it.

import { Buffered, Port, use } from "./ports/index.js";

class Serial extends Port {
  name = "serial";
  read(count: number): number {
    return count;
  }
}
use(new Serial());
new Serial().readTwice(2).toFixed();

class Buffer extends Buffered {
  constructor(public name: string) {
    super();
  }
  read(count: number): number {
    return count;
  }
  flush(): void {}
  readTwice(count: number): number {
    return super.readTwice(count);
  }
}
use(new Buffer("buffer"));

class WrongType extends Port {
  name = "wrong";
  // @ts-expect-error: `count` is a number.
  read(count: string): number {
    return count.length;
  }
}

// @ts-expect-error: `implements` asks for every member, here `read`.
class Incomplete implements Port {
  name = "incomplete";
  readTwice(count: number): number {
    return count;
  }
}

export { Incomplete, WrongType };
