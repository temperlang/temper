# IHDR by hand

    class Ihdr(
      public width: Int64,
      public height: Int64,
      public bitDepth: Int,
      public colorType: Int,
      public compressionMethod: Int,
      public filterMethod: Int,
      public interlaceMethod: Int,
    ) {}

    let encode(h: Ihdr): Bytes {
      let out = new BytesBuilder();
      out.appendU32Be(h.width);
      out.appendU32Be(h.height);
      out.appendU8(h.bitDepth);
      out.appendU8(h.colorType);
      out.appendU8(h.compressionMethod);
      out.appendU8(h.filterMethod);
      out.appendU8(h.interlaceMethod);
      out.toBytes()
    }

    let decode(b: Bytes, at: Int): Ihdr throws Bubble {
      if (b.length - at < 13) { bubble(); }
      new Ihdr(
        b.getU32Be(at),
        b.getU32Be(at + 4),
        b.getU8(at + 8),
        b.getU8(at + 9),
        b.getU8(at + 10),
        b.getU8(at + 11),
        b.getU8(at + 12),
      )
    }

    let run(n: Int): Void {
      var sum = 0i64;
      for (var i = 0; i < n; ++i) {
        let bytes = encode(new Ihdr((i % 1000).toInt64(), 78i64, 8, i % 7, 0, 0, 0));
        let back = decode(bytes, 0) orelse panic();
        sum += back.width + back.colorType.toInt64();
      }
      console.log("${sum}");
    }

    run(2000000);
