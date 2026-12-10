# Bytes benchmarks

What each backend's benchmark harness times against hand-written host
code doing the same work (RFC 663): typed reads in a loop, builder
appends, UTF-8 round trips and lossy decoding, hex and base64 round
trips, and exported functions that store or only read the bytes they're
given. Each returns a value the host checks, so the work isn't skipped.

    let { toHex, fromHex, toBase64, fromBase64 } = import("std/binary");

The sum of the `Int`s at every 4-byte offset, little endian, wrapping.

    export let sumI32Le(bytes: Bytes): Int {
      var sum = 0;
      let end = bytes.length - 3;
      for (var i = 0; i < end; i += 4) {
        sum = sum + bytes.getI32Le(i);
      }
      sum
    }

The same reads as unsigned, each an `Int64`.

    export let sumU32Le(bytes: Bytes): Int64 {
      var sum = 0i64;
      let end = bytes.length - 3;
      for (var i = 0; i < end; i += 4) {
        sum = sum + bytes.getU32Le(i);
      }
      sum
    }

The `Float64`s at every 8-byte offset, little endian, added.

    export let sumF64Le(bytes: Bytes): Float64 {
      var sum = 0.0;
      let end = bytes.length - 7;
      for (var i = 0; i < end; i += 8) {
        sum = sum + bytes.getF64Le(i);
      }
      sum
    }

The `Int64`s at every 8-byte offset, little endian, added, wrapping.

    export let sumI64Le(bytes: Bytes): Int64 {
      var sum = 0i64;
      let end = bytes.length - 7;
      for (var i = 0; i < end; i += 8) {
        sum = sum + bytes.getI64Le(i);
      }
      sum
    }

[count] records of a byte, a big-endian u16, and a little-endian i32.

    export let buildRecords(count: Int): Bytes {
      let out = new BytesBuilder();
      for (var i = 0; i < count; i += 1) {
        out.appendU8(i & 0xFF);
        out.appendU16Be(i & 0xFFFF);
        out.appendI32Le(i);
      }
      out.toBytes()
    }

[count] f32s, little endian: each `i * 0.1`, which rounds.

    export let buildFloats(count: Int): Bytes {
      let out = new BytesBuilder();
      for (var i = 0; i < count; i += 1) {
        out.appendF32Le(i.toFloat64() * 0.1);
      }
      out.toBytes()
    }

[count] f64s, little endian: each `i * 0.1`.

    export let buildF64s(count: Int): Bytes {
      let out = new BytesBuilder();
      for (var i = 0; i < count; i += 1) {
        out.appendF64Le(i.toFloat64() * 0.1);
      }
      out.toBytes()
    }

[bytes] with each 2-byte offset set again, big endian, to what it reads
there little endian.

    export let setU16s(bytes: Bytes): Bytes {
      let out = new BytesBuilder();
      out.append(bytes);
      let end = bytes.length - 1;
      for (var i = 0; i < end; i += 2) {
        out.setU16Be(i, bytes.getU16Le(i));
      }
      out.toBytes()
    }

[bytes] cut into slices of [size] and put back together: the length.

    export let concatSlices(bytes: Bytes, size: Int): Int {
      let pieces = new ListBuilder<Bytes>();
      for (var at = 0; at < bytes.length; at += size) {
        pieces.add(bytes.slice(at, at + size));
      }
      Bytes.concat(pieces).length
    }

[text] appended as UTF-8 [times] times: the length built.

    export let appendUtf8s(text: String, times: Int): Int {
      let out = new BytesBuilder();
      for (var i = 0; i < times; i += 1) {
        out.appendUtf8(text);
      }
      out.length
    }

The length of [bytes], which it only reads, so a call costs little but
whatever host code's bytes get on the way in.

    export let lengthOf(bytes: Bytes): Int { bytes.length }

The length of [bytes], which it also keeps, so host code changing them
later mustn't change what's kept.

    var lastStored: Bytes = new BytesBuilder().toBytes();

    export let storeLength(bytes: Bytes): Int {
      lastStored = bytes;
      bytes.length
    }

[text] to UTF-8 and back [times] times, the total length decoded.

    export let utf8RoundTrips(text: String, times: Int): Int {
      var total = 0;
      for (var i = 0; i < times; i += 1) {
        let back = String.fromUtf8(text.toUtf8()) orelse "";
        total = total + back.toUtf8().length;
      }
      total
    }

[bytes] decoded as UTF-8, each maximal bad part as U+FFFD.

    export let decodeLossy(bytes: Bytes): String { String.fromUtf8Lossy(bytes) }

[bytes] to hex and back, and to base64 and back: the length back.

    export let hexRoundTrip(bytes: Bytes): Int {
      (fromHex(toHex(bytes)) orelse panic()).length
    }

    export let base64RoundTrip(bytes: Bytes): Int {
      (fromBase64(toBase64(bytes)) orelse panic()).length
    }
