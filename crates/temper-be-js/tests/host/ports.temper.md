# Ports

Interfaces for host code to implement, in `extends.mjs` and `extends.ts`.

An abstract method, an abstract property, and a default method:

    export interface Port {
      public read(count: Int): Int;
      public get name(): String;
      public readTwice(count: Int): Int { read(count) + read(count) }
    }

One that inherits all of those, and adds a method without a result:

    export interface Buffered extends Port {
      public flush(): Void;
    }

One whose abstract method has the name of `Port`'s default one:

    export interface Twice {
      public readTwice(count: Int): Int;
    }

A class that has to pick between two defaults, with an optional
parameter to pass on or leave out:

    export interface Adds {
      public combine(n: Int, by: Int = 7): Int { n + by }
    }
    export interface Multiplies extends Adds {
      public combine(n: Int, by: Int = 7): Int { n * by }
    }
    export class Combiner extends Multiplies {}

And uses of them:

    export let use(port: Port): String { "${port.name} ${port.read(3)} ${port.readTwice(3)}" }
    export let isPort(x: AnyValue): Boolean { x is Port }
