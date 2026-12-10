# Bytes at the boundary

What host code gives a library and takes from it (RFC 663's B14): a
module value and a class's field that keep the bytes they're given,
and the functions and members that give them back, some of them `Bytes?`.
Each backend's host test changes the arrays it passed and was given,
then checks that the library's bytes are as they were. Code within the
library passes its own bytes, which nothing copies.

    let toHex(b: Bytes): String {
      let out = new StringBuilder();
      for (var i = 0; i < b.length; i += 1) {
        let v = b[i];
        if (v < 16) { out.append("0"); }
        out.append(v.toString(16));
      }
      out.toString()
    }

    var kept: Bytes = new BytesBuilder().toBytes();

    export let keep(data: Bytes): Void { kept = data; }

    export let keepMaybe(data: Bytes?): Void {
      if (data != null) { kept = data; }
    }

    export let held(): Bytes { kept }

    export let heldIf(present: Boolean): Bytes? {
      if (present) { kept } else { null }
    }

    export let heldHex(): String { toHex(kept) }

    export class Box {
      private stored: Bytes;
      public constructor(data: Bytes) {
        this.stored = data;
      }
      public get bytes(): Bytes { stored }
      public hex(): String { toHex(stored) }
    }

An exported function that only reads the bytes it's given, or gives
them back, copies nothing: host code gets back the very array it gave.

    export let same(data: Bytes): Bytes { data }

    export let decoded(data: Bytes): String {
      let strict = String.fromUtf8(data) orelse "invalid";
      "${strict} ${String.fromUtf8Lossy(data)}"
    }

A list of bytes kept is copied, and each of its elements.

    var keptList: List<Bytes> = [];

    export let keepAll(parts: List<Bytes>): Void { keptList = parts; }

    export let keptAllHex(): String {
      keptList.join(",") { (b: Bytes): String => toHex(b) }
    }

A public field, which host code reads through the class's getter.

    export class Packet(public payload: Bytes) {}

An interface that host code may implement, keeping and changing what
it's given.

    export interface Sink {
      public take(data: Bytes): Void;
    }

    export let feed(sink: Sink): Void { sink.take(kept); }

    keep(hex"01 02");
    let box = new Box(held());
    console.log("${heldHex()} ${box.hex()} ${(heldIf(true) ?? box.bytes).length}");

```log
0102 0102 2
```

A local that a closure assigns is read where it's written, before a
later operand that calls the closure, though that operand's `orelse`
runs as statements before the expression on some backends.

    let counted(one: Int): Int {
      var n = 0;
      let next(): Int { n += 1; n }
      n + ((next() / one) orelse 0)
    }

    let thrown(): Int {
      var n = 0;
      let next(): Int throws Bubble { n += 1; n }
      n + (next() orelse 0)
    }

    console.log(counted(1).toString());
    console.log(thrown().toString());

```log
1
1
```
