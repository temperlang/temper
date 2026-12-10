# IHDR by its layout

    let { layout, be, u8, u32 } = import("std/binary");

    @layout @be @data class Ihdr(
      @u32 public width: Int64,
      @u32 public height: Int64,
      @u8 public bitDepth: Int,
      @u8 public colorType: Int,
      @u8 public compressionMethod: Int,
      @u8 public filterMethod: Int,
      @u8 public interlaceMethod: Int,
    ) {}

    let run(n: Int): Void {
      var sum = 0i64;
      for (var i = 0; i < n; ++i) {
        let bytes = new Ihdr((i % 1000).toInt64(), 78i64, 8, i % 7, 0, 0, 0).encode();
        let back = Ihdr.decode(bytes, 0) orelse panic();
        sum += back.width + back.colorType.toInt64();
      }
      console.log("${sum}");
    }

    run(2000000);
