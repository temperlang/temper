package bytes_matrix;

import java.util.List;
import java.util.function.Consumer;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.BytesBuilder;
import temper.core.Core.Console;

public final class BytesMatrixGlobal {
    private BytesMatrixGlobal() {}

    static final List<Integer> u8s;
    static final List<Integer> i8s;
    static final List<Integer> u16s;
    static final List<Integer> i16s;
    static final List<Integer> i32s;
    static final List<Long> u32s;
    static final List<Long> i64s;
    static final List<Double> f32s;
    static final List<Double> f64s;
    static final String text;
    static final byte[] g6;
    static final byte[] g7;
    static final List<Double> edges;

    static String toHex(byte[] b) {
        StringBuilder out = new StringBuilder();
        {
            int i = 0;
            while (i < Core.bytesLength(b)) {
                int v = Core.bytesGet(b, i);
                if (v < 16) {
                    out.append("0");
                }
                out.append(Integer.toString(v, 16));
                i = i + 1;
            }
        }
        return out.toString();
    }

    static byte[] written(Consumer<BytesBuilder> f) {
        BytesBuilder b = Core.bytesBuilderConstructor();
        f.accept(b);
        return Core.bytesBuilderToBytes(b);
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("bytes_matrix"));
        byte[] bytes = new byte[] { 0, 1, 127, -128, -1, -128, -1, 0, 1, 127 };
        byte[] bytes2 = new byte[] { 0, 0, 0, 0, 0, 1, 1, 0, 18, 52, 52, 18, 127, -1, -1, 127, -128, 0, 0, -128, -1, -1, -1, -1 };
        byte[] bytes3 = new byte[] { -128, 0, 0, -128, -1, -1, -1, -1, 0, 0, 0, 0, 0, 1, 1, 0, 127, -1, -1, 127 };
        byte[] bytes4 = new byte[] { -128, 0, 0, 0, 0, 0, 0, -128, -1, -1, -1, -1, -1, -1, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 18, 52, 86, 120, 120, 86, 52, 18, 127, -1, -1, -1, -1, -1, -1, 127 };
        byte[] bytes5 = new byte[] { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 18, 52, 86, 120, 120, 86, 52, 18, -128, 0, 0, 0, 0, 0, 0, -128, -1, -1, -1, -1, -1, -1, -1, -1 };
        byte[] bytes6 = new byte[] { -128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -128, -128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -128, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 35, 69, 103, -119, -85, -51, -17, -17, -51, -85, -119, 103, 69, 35, 1, 1, 35, 69, 103, -119, -85, -51, -17, -17, -51, -85, -119, 103, 69, 35, 1, 127, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 127, 127, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 127 };
        byte[] bytes7 = new byte[] { 0, 0, 0, 0, 0, 0, 0, 0, -128, 0, 0, 0, 0, 0, 0, -128, 63, -128, 0, 0, 0, 0, -128, 63, -65, -64, 0, 0, 0, 0, -64, -65, 62, -86, -86, -85, -85, -86, -86, 62, 127, 127, -1, -1, -1, -1, 127, 127, 0, -128, 0, 0, 0, 0, -128, 0, 0, 0, 0, 1, 1, 0, 0, 0, 127, -128, 0, 0, 0, 0, -128, 127, -1, -128, 0, 0, 0, 0, -128, -1, 127, -64, 0, 0, 0, 0, -64, 127 };
        byte[] bytes8 = new byte[] { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -128, 63, -16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -16, 63, -65, -8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -8, -65, 63, -43, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, -43, 63, 127, -17, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -17, 127, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 127, -16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -16, 127, -1, -16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -16, -1, 127, -8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -8, 127 };
        byte[] bytes9 = new byte[] { 65, 0, 127, -62, -128, -33, -65, -32, -96, -128, -19, -97, -65, -18, -128, -128, -17, -65, -67, -17, -65, -65, -16, -112, -128, -128, -12, -113, -65, -65 };
        int int32Min = -2147483647 - 1;
        long int64Min = -9223372036854775807L - 1L;
        double two = 2.0;
        u8s = List.<Integer>of(0, 1, 127, 128, 255);
        i8s = List.<Integer>of(-128, -1, 0, 1, 127);
        u16s = List.<Integer>of(0, 1, 4660, 32767, 32768, 65535);
        i16s = List.<Integer>of(-32768, -1, 0, 1, 32767);
        i32s = List.<Integer>of(int32Min, -1, 0, 1, 305419896, 2147483647);
        u32s = List.<Long>of(0L, 1L, 305419896L, 2147483648L, 4294967295L);
        i64s = List.<Long>of(int64Min, -1L, 0L, 1L, 81985529216486895L, 9223372036854775807L);
        f32s = List.<Double>of(0.0, -0.0, 1.0, -1.5, 0.3333333333333333, (two - Math.pow(two, -23.0)) * Math.pow(two, 127.0), Math.pow(two, -126.0), Math.pow(two, -149.0), Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, Double.NaN);
        f64s = List.<Double>of(0.0, -0.0, 1.0, -1.5, 0.3333333333333333, (two - Math.pow(two, -52.0)) * Math.pow(two, 1023.0), Math.pow(two, -1022.0), Math.pow(two, -1074.0), Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, Double.NaN);
        text = "A\u0000\u007f\u0080߿ࠀ퟿�￿𐀀􏿿";
        Consumer<BytesBuilder> fn = b -> {
            {
                int length = u8s.size();
                int i = 0;
                while (i < length) {
                    int v = Core.listGet(u8s, i);
                    i = i + 1;
                    Core.bytesBuilderAppendU8(b, v);
                }
            }
            {
                int length = i8s.size();
                int i = 0;
                while (i < length) {
                    int v = Core.listGet(i8s, i);
                    i = i + 1;
                    Core.bytesBuilderAppendI8(b, v);
                }
            }
        };
        Consumer<BytesBuilder> fn2 = b -> {
            {
                int length = u16s.size();
                int i = 0;
                while (i < length) {
                    int v = Core.listGet(u16s, i);
                    i = i + 1;
                    Core.bytesBuilderAppendU16Be(b, v);
                    Core.bytesBuilderAppendU16Le(b, v);
                }
            }
        };
        Consumer<BytesBuilder> fn3 = b -> {
            {
                int length = i16s.size();
                int i = 0;
                while (i < length) {
                    int v = Core.listGet(i16s, i);
                    i = i + 1;
                    Core.bytesBuilderAppendI16Be(b, v);
                    Core.bytesBuilderAppendI16Le(b, v);
                }
            }
        };
        Consumer<BytesBuilder> fn4 = b -> {
            {
                int length = i32s.size();
                int i = 0;
                while (i < length) {
                    int v = Core.listGet(i32s, i);
                    i = i + 1;
                    Core.bytesBuilderAppendI32Be(b, v);
                    Core.bytesBuilderAppendI32Le(b, v);
                }
            }
        };
        Consumer<BytesBuilder> fn5 = b -> {
            {
                int length = u32s.size();
                int i = 0;
                while (i < length) {
                    long v = Core.listGet(u32s, i);
                    i = i + 1;
                    Core.bytesBuilderAppendU32Be(b, v);
                    Core.bytesBuilderAppendU32Le(b, v);
                }
            }
        };
        Consumer<BytesBuilder> fn6 = b -> {
            {
                int length = i64s.size();
                int i = 0;
                while (i < length) {
                    long v = Core.listGet(i64s, i);
                    i = i + 1;
                    Core.bytesBuilderAppendI64Be(b, v);
                    Core.bytesBuilderAppendI64Le(b, v);
                    Core.bytesBuilderAppendI64Be(b, v);
                    Core.bytesBuilderAppendI64Le(b, v);
                }
            }
        };
        Consumer<BytesBuilder> fn7 = b -> {
            {
                int length = f32s.size();
                int i = 0;
                while (i < length) {
                    double v = Core.listGet(f32s, i);
                    i = i + 1;
                    Core.bytesBuilderAppendF32Be(b, v);
                    Core.bytesBuilderAppendF32Le(b, v);
                }
            }
        };
        Consumer<BytesBuilder> fn8 = b -> {
            {
                int length = f64s.size();
                int i = 0;
                while (i < length) {
                    double v = Core.listGet(f64s, i);
                    i = i + 1;
                    Core.bytesBuilderAppendF64Be(b, v);
                    Core.bytesBuilderAppendF64Le(b, v);
                }
            }
        };
        List<byte[]> groups = List.<byte[]>of(written(fn), written(fn2), written(fn3), written(fn4), written(fn5), written(fn6), written(fn7), written(fn8), written(b -> Core.bytesBuilderAppendUtf8(b, text)));
        {
            int length = groups.size();
            int i2 = 0;
            while (i2 < length) {
                byte[] g = Core.listGet(groups, i2);
                i2 = i2 + 1;
                console.log(toHex(g));
            }
        }
        List<byte[]> goldens = List.<byte[]>of(bytes, bytes2, bytes3, bytes4, bytes5, bytes6, bytes7, bytes8, bytes9);
        boolean same = true;
        {
            int i = 0;
            while (i < groups.size()) {
                same = same && Core.bytesEq(Core.listGet(groups, i), Core.listGet(goldens, i));
                i = i + 1;
            }
        }
        console.log("same " + same);
        StringBuilder line = new StringBuilder();
        byte[] g0 = Core.listGet(goldens, 0);
        {
            int at = 0;
            while (at < 5) {
                line.append(" " + Core.bytesGet(g0, at));
                at = at + 1;
            }
        }
        {
            int at2 = 5;
            while (at2 < 10) {
                line.append(" " + Core.bytesGetI8(g0, at2));
                at2 = at2 + 1;
            }
        }
        console.log("u8 i8:" + line.toString());
        byte[] g1 = Core.listGet(goldens, 1);
        StringBuilder u16Line = new StringBuilder();
        {
            int at3 = 0;
            while (at3 < Core.bytesLength(g1)) {
                u16Line.append(" " + Core.bytesGetU16Be(g1, at3) + "/" + Core.bytesGetU16Le(g1, at3 + 2));
                at3 = at3 + 4;
            }
        }
        console.log("u16:" + u16Line.toString());
        byte[] g2 = Core.listGet(goldens, 2);
        StringBuilder i16Line = new StringBuilder();
        {
            int at4 = 0;
            while (at4 < Core.bytesLength(g2)) {
                i16Line.append(" " + Core.bytesGetI16Be(g2, at4) + "/" + Core.bytesGetI16Le(g2, at4 + 2));
                at4 = at4 + 4;
            }
        }
        console.log("i16:" + i16Line.toString());
        byte[] g3 = Core.listGet(goldens, 3);
        StringBuilder i32Line = new StringBuilder();
        {
            int at5 = 0;
            while (at5 < Core.bytesLength(g3)) {
                i32Line.append(" " + Core.bytesGetI32Be(g3, at5) + "/" + Core.bytesGetI32Le(g3, at5 + 4));
                at5 = at5 + 8;
            }
        }
        console.log("i32:" + i32Line.toString());
        byte[] g4 = Core.listGet(goldens, 4);
        StringBuilder u32Line = new StringBuilder();
        {
            int at6 = 0;
            while (at6 < Core.bytesLength(g4)) {
                u32Line.append(" " + Long.toString(Core.bytesGetU32Be(g4, at6)) + "/" + Long.toString(Core.bytesGetU32Le(g4, at6 + 4)));
                at6 = at6 + 8;
            }
        }
        console.log("u32:" + u32Line.toString());
        byte[] g5 = Core.listGet(goldens, 5);
        StringBuilder i64Line = new StringBuilder();
        {
            int at7 = 0;
            while (at7 < Core.bytesLength(g5)) {
                i64Line.append(" " + Long.toString(Core.bytesGetI64Be(g5, at7)) + "/" + Long.toString(Core.bytesGetI64Le(g5, at7 + 8)) + "/" + Long.toString(Core.bytesGetI64Be(g5, at7 + 16)) + "/" + Long.toString(Core.bytesGetI64Le(g5, at7 + 24)));
                at7 = at7 + 32;
            }
        }
        console.log("i64 u64:" + i64Line.toString());
        g6 = Core.listGet(goldens, 6);
        Consumer<BytesBuilder> fn10 = b -> {
            {
                int at = 0;
                while (at < Core.bytesLength(g6)) {
                    Core.bytesBuilderAppendF32Be(b, Core.bytesGetF32Be(g6, at));
                    Core.bytesBuilderAppendF32Le(b, Core.bytesGetF32Le(g6, at + 4));
                    at = at + 8;
                }
            }
        };
        byte[] f32Back = written(fn10);
        g7 = Core.listGet(goldens, 7);
        Consumer<BytesBuilder> fn11 = b -> {
            {
                int at = 0;
                while (at < Core.bytesLength(g7)) {
                    Core.bytesBuilderAppendF64Be(b, Core.bytesGetF64Be(g7, at));
                    Core.bytesBuilderAppendF64Le(b, Core.bytesGetF64Le(g7, at + 8));
                    at = at + 16;
                }
            }
        };
        byte[] f64Back = written(fn11);
        console.log("f32 " + Core.bytesEq(f32Back, g6) + " " + Core.float64ToString(Core.bytesGetF32Be(g6, 16)) + " " + Core.float64ToString(Core.bytesGetF32Le(g6, 28)) + " f64 " + Core.bytesEq(f64Back, g7) + " " + Core.float64ToString(Core.bytesGetF64Be(g7, 48)));
        String decoded;
        try {
            decoded = Core.stringFromUtf8(Core.listGet(goldens, 8));
        } catch (RuntimeException ignored) {
            decoded = "invalid";
        }
        StringBuilder codes = new StringBuilder();
        {
            int i3 = 0;
            while (Core.stringHasIndex(decoded, i3)) {
                int c = Core.stringGet(decoded, i3);
                i3 = Core.stringNext(decoded, i3);
                codes.append(" " + Integer.toString(c, 16));
            }
        }
        console.log("utf-8 " + decoded.equals(text) + ":" + codes.toString());
        double largest32 = (two - Math.pow(two, -23.0)) * Math.pow(two, 127.0);
        edges = List.<Double>of(0.3333333333333333, 1.0 + Math.pow(two, -24.0), 1.0 + 3.0 * Math.pow(two, -24.0), largest32 + Math.pow(two, 102.0), largest32 + Math.pow(two, 103.0), -0.0, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, Double.NaN);
        Consumer<BytesBuilder> fn12 = b -> {
            {
                int length = edges.size();
                int i = 0;
                while (i < length) {
                    double x = Core.listGet(edges, i);
                    i = i + 1;
                    Core.bytesBuilderAppendI32Be(b, Core.float64ToFloat32Bits(x));
                }
            }
        };
        console.log(toHex(written(fn12)));
        Consumer<BytesBuilder> fn13 = b -> {
            {
                int length = edges.size();
                int i = 0;
                while (i < length) {
                    double x = Core.listGet(edges, i);
                    i = i + 1;
                    Core.bytesBuilderAppendF64Be(b, Core.float64RoundToFloat32(x));
                }
            }
        };
        console.log(toHex(written(fn13)));
    }
}
