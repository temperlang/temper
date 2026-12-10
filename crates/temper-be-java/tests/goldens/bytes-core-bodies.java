package bytes;

import java.util.List;
import java.util.function.Consumer;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.BytesBuilder;
import temper.core.Core.Console;

public final class BytesGlobal {
    private BytesGlobal() {}

    static final int int32Min;
    static final long int64Min;
    static final double two;
    static final double largest;

    static int float64ToFloat32Bits(double float64) {
        if (Double.compare(float64, Double.NaN) == 0) {
            return 2143289344;
        }
        int sign = 0;
        double a = float64;
        if (Double.compare(a, 0.0) < 0) {
            sign = -2147483647 - 1;
            a = -a;
        }
        double p1 = 2.0;
        double p2 = p1 * p1;
        double p4 = p2 * p2;
        double p8 = p4 * p4;
        double p16 = p8 * p8;
        double p32 = p16 * p16;
        double p64 = p32 * p32;
        double p128 = p64 * p64;
        if (Double.compare(a, p128) >= 0) {
            return sign | 2139095040;
        }
        double whole = p32 * p16 * p4;
        if (Double.compare(a * p128, p2) < 0) {
            double units = a * p128 * p16 * p4 * p1;
            return sign | (int) (units + whole - whole);
        }
        double h1 = 0.5;
        double h2 = h1 * h1;
        double h4 = h2 * h2;
        double h8 = h4 * h4;
        double h16 = h8 * h8;
        double h32 = h16 * h16;
        double h64 = h32 * h32;
        double h128 = h64 * h64;
        double m = a * p128 * h2;
        double exponent = -126.0;
        if (Double.compare(m, p128) >= 0) {
            m = m * h128;
            exponent = exponent + 128.0;
        }
        if (Double.compare(m, p64) >= 0) {
            m = m * h64;
            exponent = exponent + 64.0;
        }
        if (Double.compare(m, p32) >= 0) {
            m = m * h32;
            exponent = exponent + 32.0;
        }
        if (Double.compare(m, p16) >= 0) {
            m = m * h16;
            exponent = exponent + 16.0;
        }
        if (Double.compare(m, p8) >= 0) {
            m = m * h8;
            exponent = exponent + 8.0;
        }
        if (Double.compare(m, p4) >= 0) {
            m = m * h4;
            exponent = exponent + 4.0;
        }
        if (Double.compare(m, p2) >= 0) {
            m = m * h2;
            exponent = exponent + 2.0;
        }
        if (Double.compare(m, p1) >= 0) {
            m = m * h1;
            exponent = exponent + 1.0;
        }
        double unit = p16 * p4 * p2 * p1;
        double significand = m * unit + whole - whole;
        return sign | (int) ((exponent + 126.0) * unit + significand);
    }

    static void bytesBuilderAppendF32Be(BytesBuilder bytesBuilder, double value) {
        Core.bytesBuilderAppendI32Be(bytesBuilder, float64ToFloat32Bits(value));
    }

    static void bytesBuilderAppendF32Le(BytesBuilder bytesBuilder, double value) {
        Core.bytesBuilderAppendI32Le(bytesBuilder, float64ToFloat32Bits(value));
    }

    static double float64FromFloat32Bits(int bits) {
        int exponent = (bits >> 23) & 255;
        double fraction = (double) (bits & 8388607);
        double magnitude = Double.POSITIVE_INFINITY;
        if (exponent == 255 && Double.compare(fraction, 0.0) != 0) {
            return Double.NaN;
        }
        if (exponent != 255) {
            double p1 = 2.0;
            double p2 = p1 * p1;
            double p4 = p2 * p2;
            double p8 = p4 * p4;
            double p16 = p8 * p8;
            double p32 = p16 * p16;
            double p64 = p32 * p32;
            double p128 = p64 * p64;
            double h1 = 0.5;
            double h4 = h1 * h1 * h1 * h1;
            double h16 = h4 * h4 * h4 * h4;
            double h128 = h16 * h16 * h16 * h16 * h16 * h16 * h16 * h16;
            int scale = exponent;
            magnitude = fraction;
            if (exponent != 0) {
                magnitude = fraction + p16 * p4 * p2 * p1;
                scale = scale - 1;
            }
            magnitude = magnitude * (h128 * h16 * h4 * h1);
            if (scale >= 128) {
                magnitude = magnitude * p128;
                scale = scale - 128;
            }
            if (scale >= 64) {
                magnitude = magnitude * p64;
                scale = scale - 64;
            }
            if (scale >= 32) {
                magnitude = magnitude * p32;
                scale = scale - 32;
            }
            if (scale >= 16) {
                magnitude = magnitude * p16;
                scale = scale - 16;
            }
            if (scale >= 8) {
                magnitude = magnitude * p8;
                scale = scale - 8;
            }
            if (scale >= 4) {
                magnitude = magnitude * p4;
                scale = scale - 4;
            }
            if (scale >= 2) {
                magnitude = magnitude * p2;
                scale = scale - 2;
            }
            if (scale >= 1) {
                magnitude = magnitude * p1;
            }
        }
        if (bits < 0) {
            return -magnitude;
        } else {
            return magnitude;
        }
    }

    static double bytesGetF32Be(byte[] bytes, int offset) {
        return float64FromFloat32Bits(Core.bytesGetI32Be(bytes, offset));
    }

    static double bytesGetF32Le(byte[] bytes, int offset) {
        return float64FromFloat32Bits(Core.bytesGetI32Le(bytes, offset));
    }

    static int utf8SequenceLength(byte[] bytes, int at) {
        int lead = Core.bytesGet(bytes, at);
        if (lead < 128) {
            return 1;
        }
        int length;
        int low = 128;
        int high = 191;
        if (194 <= lead && lead <= 223) {
            length = 2;
        } else if (224 <= lead && lead <= 239) {
            length = 3;
            if (lead == 224) {
                low = 160;
            } else if (lead == 237) {
                high = 159;
            }
        } else if (240 <= lead && lead <= 244) {
            length = 4;
            if (lead == 240) {
                low = 144;
            } else if (lead == 244) {
                high = 143;
            }
        } else {
            return -1;
        }
        int available = Core.bytesLength(bytes) - at;
        if (available < 2) {
            return -1;
        }
        int second = Core.bytesGet(bytes, at + 1);
        if (second < low || second > high) {
            return -1;
        }
        if (length == 2) {
            return 2;
        }
        if (available < 3) {
            return -2;
        }
        int third = Core.bytesGet(bytes, at + 2);
        if (third < 128 || third > 191) {
            return -2;
        }
        if (length == 3) {
            return 3;
        }
        if (available < 4) {
            return -3;
        }
        int fourth = Core.bytesGet(bytes, at + 3);
        if (fourth < 128 || fourth > 191) {
            return -3;
        }
        return 4;
    }

    static int utf8ValidUntil(byte[] bytes, int begin) {
        int end = Core.bytesLength(bytes);
        int at = begin;
        while (at < end) {
            if (Core.bytesGet(bytes, at) < 128) {
                at = at + 1;
            } else {
                int length = utf8SequenceLength(bytes, at);
                if (length < 0) {
                    return at;
                }
                at = at + length;
            }
        }
        return end;
    }

    static String stringFromUtf8(byte[] bytes) {
        int end = Core.bytesLength(bytes);
        if (utf8ValidUntil(bytes, 0) < end) {
            throw Core.bubble();
        }
        return Core.fromValidUtf8(bytes, 0, end);
    }

    static String stringFromUtf8Lossy(byte[] bytes) {
        int end = Core.bytesLength(bytes);
        int bad = utf8ValidUntil(bytes, 0);
        if (bad == end) {
            return Core.fromValidUtf8(bytes, 0, end);
        }
        StringBuilder out = new StringBuilder();
        int at = 0;
        while (bad < end) {
            out.append(Core.fromValidUtf8(bytes, at, bad));
            out.append("�");
            at = bad - utf8SequenceLength(bytes, bad);
            bad = utf8ValidUntil(bytes, at);
        }
        out.append(Core.fromValidUtf8(bytes, at, end));
        return out.toString();
    }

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

    static byte[] built(Consumer<BytesBuilder> f) {
        BytesBuilder b = Core.bytesBuilderConstructor();
        f.accept(b);
        return Core.bytesBuilderToBytes(b);
    }

    static String codes(String s) {
        StringBuilder out = new StringBuilder();
        {
            int i = 0;
            while (Core.stringHasIndex(s, i)) {
                int c = Core.stringGet(s, i);
                i = Core.stringNext(s, i);
                out.append(" " + Integer.toString(c, 16));
            }
        }
        return out.toString();
    }

    static byte[] bad(List<Integer> values) {
        Consumer<BytesBuilder> fn = b -> {
            {
                int length = values.size();
                int i = 0;
                while (i < length) {
                    int v = Core.listGet(values, i);
                    i = i + 1;
                    Core.bytesBuilderAppendU8(b, v);
                }
            }
        };
        return built(fn);
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("bytes"));
        byte[] bytes2 = new byte[] { 0, -1, 127 };
        byte[] bytes3 = new byte[] { -54, -2 };
        byte[] bytes4 = new byte[] { 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, -128, -127, -126, -125, -124, -123, -122, -121, -120, -119, -118, -117, -116, -115, -114, -113, -112, -111, -110, -109, -108, -107, -106, -105, -104, -103, -102, -101, -100, -99, -98, -97, -96, -95, -94, -93, -92, -91, -90, -89, -88, -87, -86, -85, -84, -83, -82, -81, -80, -79, -78, -77, -76, -75, -74, -73, -72, -71, -70, -69, -68, -67, -66, -65, -64, -63, -62, -61, -60, -59, -58, -57, -56, -55, -54, -53, -52, -51, -50, -49, -48, -47, -46, -45, -44, -43, -42, -41, -40, -39, -38, -37, -36, -35, -34, -33, -32, -31, -30, -29, -28, -27, -26, -25, -24, -23, -22, -21, -20, -19, -18, -17, -16, -15, -14, -13, -12, -11, -10, -9, -8, -7, -6, -5, -4, -3, -2, -1 };
        Consumer<BytesBuilder> fn = b2 -> {
            Core.bytesBuilderAppendU8(b2, 97);
            Core.bytesBuilderAppendU8(b2, 98);
            Core.bytesBuilderAppendU8(b2, 99);
        };
        byte[] abc = built(fn);
        byte[] same = built(b2 -> Core.bytesBuilderAppendUtf8(b2, "abc"));
        byte[] joined = Core.bytesConcat(List.<byte[]>of(Core.bytesSlice(abc, 0, 1), Core.bytesSlice(abc, 1, 3)));
        console.log(Core.bytesLength(abc) + " " + Core.bytesGet(abc, 0) + " " + Core.bytesGet(abc, 2) + " " + toHex(Core.bytesSlice(abc, 1, 9)) + " [" + toHex(Core.bytesSlice(abc, 2, 1)) + "]");
        console.log(Core.bytesEq(abc, same) + " " + Core.bytesEq(abc, joined) + " " + Core.bytesEq(abc, Core.bytesSlice(abc, 0, 2)) + " " + !Core.bytesEq(abc, same));
        byte[] literal = bytes2;
        Consumer<BytesBuilder> fn3 = b2 -> {
            Core.bytesBuilderAppendU8(b2, 0);
            Core.bytesBuilderAppendU8(b2, 255);
            Core.bytesBuilderAppendU8(b2, 127);
        };
        console.log(Core.bytesEq(literal, built(fn3)) + " " + toHex(bytes3));
        byte[] every = bytes4;
        Consumer<BytesBuilder> fn4 = b2 -> {
            {
                int i = 0;
                while (i < 256) {
                    Core.bytesBuilderAppendU8(b2, i);
                    i = i + 1;
                }
            }
        };
        console.log(Core.bytesLength(every) + " " + Core.bytesGet(every, 0) + " " + Core.bytesGet(every, 127) + " " + Core.bytesGet(every, 255) + " " + Core.bytesEq(every, built(fn4)));
        BytesBuilder b = Core.bytesBuilderConstructor();
        Core.bytesBuilderAppendU8(b, 1);
        byte[] first = Core.bytesBuilderToBytes(b);
        Core.bytesBuilderSetU8(b, 0, 2);
        Core.bytesBuilderAppendU16Be(b, 0);
        Core.bytesBuilderAppendUtf8(b, "hi");
        Core.bytesBuilderSetU16Be(b, 1, b.length() - 3);
        console.log(toHex(first) + " " + toHex(Core.bytesBuilderToBytes(b)));
        Consumer<BytesBuilder> fn5 = b2 -> {
            Core.bytesBuilderAppendU8(b2, 0);
            Core.bytesBuilderAppendU8(b2, 255);
            Core.bytesBuilderAppendI8(b2, -128);
            Core.bytesBuilderAppendI8(b2, 127);
        };
        console.log(toHex(built(fn5)));
        Consumer<BytesBuilder> fn6 = b2 -> {
            Core.bytesBuilderAppendU16Be(b2, 4660);
            Core.bytesBuilderAppendU16Le(b2, 4660);
            Core.bytesBuilderAppendU16Le(b2, 65535);
        };
        console.log(toHex(built(fn6)));
        Consumer<BytesBuilder> fn7 = b2 -> {
            Core.bytesBuilderAppendI16Be(b2, -2);
            Core.bytesBuilderAppendI16Le(b2, -32768);
            Core.bytesBuilderAppendI16Be(b2, 32767);
        };
        console.log(toHex(built(fn7)));
        int32Min = -2147483647 - 1;
        Consumer<BytesBuilder> fn8 = b2 -> {
            Core.bytesBuilderAppendI32Be(b2, int32Min);
            Core.bytesBuilderAppendI32Le(b2, int32Min);
            Core.bytesBuilderAppendI32Be(b2, 2147483647);
        };
        console.log(toHex(built(fn8)));
        Consumer<BytesBuilder> fn9 = b2 -> {
            Core.bytesBuilderAppendU32Be(b2, 4294967295L);
            Core.bytesBuilderAppendU32Le(b2, 16909060L);
        };
        console.log(toHex(built(fn9)));
        int64Min = -9223372036854775807L - 1L;
        Consumer<BytesBuilder> fn10 = b2 -> {
            Core.bytesBuilderAppendI64Be(b2, int64Min);
            Core.bytesBuilderAppendI64Le(b2, 9223372036854775807L);
        };
        console.log(toHex(built(fn10)));
        Consumer<BytesBuilder> fn11 = b2 -> {
            Core.bytesBuilderAppendI64Be(b2, -1L);
            Core.bytesBuilderAppendI64Le(b2, 72623859790382856L);
        };
        console.log(toHex(built(fn11)));
        Consumer<BytesBuilder> fn12 = b2 -> {
            Core.bytesBuilderAppendU8(b2, 128);
            Core.bytesBuilderAppendU16Le(b2, 65534);
            Core.bytesBuilderAppendU32Be(b2, 4294967295L);
            Core.bytesBuilderAppendI64Le(b2, int64Min);
            Core.bytesBuilderAppendI64Be(b2, -1L);
        };
        byte[] w = built(fn12);
        console.log(Core.bytesGet(w, 0) + " " + Core.bytesGetI8(w, 0) + " " + Core.bytesGetU16Le(w, 1) + " " + Core.bytesGetI16Le(w, 1) + " " + Core.bytesGetU16Be(w, 1));
        console.log(Long.toString(Core.bytesGetU32Be(w, 3)) + " " + Core.bytesGetI32Be(w, 3) + " " + Long.toString(Core.bytesGetU32Le(w, 3)));
        console.log(Long.toString(Core.bytesGetI64Le(w, 7)) + " " + Long.toString(Core.bytesGetI64Be(w, 7)) + " " + Long.toString(Core.bytesGetI64Be(w, 15)) + " " + Long.toString(Core.bytesGetI64Le(w, 15)));
        two = 2.0;
        largest = (two - Math.pow(two, -23.0)) * Math.pow(two, 127.0);
        Consumer<BytesBuilder> fn13 = b2 -> {
            bytesBuilderAppendF32Be(b2, 0.3333333333333333);
            bytesBuilderAppendF32Be(b2, 1.0 + Math.pow(two, -24.0));
            bytesBuilderAppendF32Be(b2, 1.0 + 3.0 * Math.pow(two, -24.0));
            bytesBuilderAppendF32Be(b2, largest);
            bytesBuilderAppendF32Be(b2, largest + Math.pow(two, 102.0));
            bytesBuilderAppendF32Be(b2, largest + Math.pow(two, 103.0));
            bytesBuilderAppendF32Le(b2, -0.0);
            bytesBuilderAppendF32Be(b2, Double.POSITIVE_INFINITY);
            bytesBuilderAppendF32Be(b2, Double.NEGATIVE_INFINITY);
            bytesBuilderAppendF32Be(b2, Double.NaN);
        };
        byte[] f32s = built(fn13);
        {
            int i = 0;
            while (i < Core.bytesLength(f32s)) {
                console.log(toHex(Core.bytesSlice(f32s, i, i + 4)));
                i = i + 4;
            }
        }
        console.log(Core.float64ToString(bytesGetF32Be(f32s, 0)) + " " + (Double.compare(bytesGetF32Be(f32s, 12), largest) == 0) + " " + Core.float64ToString(bytesGetF32Le(f32s, 24)) + " " + Core.float64ToString(bytesGetF32Be(f32s, 36)));
        Consumer<BytesBuilder> fn14 = b2 -> {
            Core.bytesBuilderAppendF64Be(b2, 1.5);
            Core.bytesBuilderAppendF64Le(b2, -0.0);
            Core.bytesBuilderAppendF64Be(b2, Double.NaN);
        };
        byte[] f64s = built(fn14);
        console.log(toHex(f64s));
        console.log(Core.float64ToString(Core.bytesGetF64Be(f64s, 0)) + " " + Core.float64ToString(Core.bytesGetF64Le(f64s, 8)) + " " + Core.float64ToString(Core.bytesGetF64Be(f64s, 16)));
        String text = "Aé€😀";
        byte[] utf8 = Core.stringToUtf8(text);
        String t = toHex(utf8) + " ";
        String t2;
        try {
            t2 = stringFromUtf8(utf8);
        } catch (RuntimeException ignored) {
            t2 = "invalid";
        }
        console.log(t + t2.equals(text));
        {
            List<List<Integer>> list = List.<List<Integer>>of(List.<Integer>of(192, 175), List.<Integer>of(237, 160, 128), List.<Integer>of(244, 144, 128, 128), List.<Integer>of(226, 130));
            int length = list.size();
            int i2 = 0;
            while (i2 < length) {
                List<Integer> input = Core.listGet(list, i2);
                i2 = i2 + 1;
                byte[] bytes = bad(input);
                String t3 = toHex(bytes) + ": ";
                String t4;
                try {
                    t4 = stringFromUtf8(bytes);
                } catch (RuntimeException ignored2) {
                    t4 = "invalid";
                }
                console.log(t3 + t4 + codes(stringFromUtf8Lossy(bytes)));
            }
        }
        String lossy = stringFromUtf8Lossy(bad(List.<Integer>of(225, 128, 226, 240, 145, 146, 241, 191, 65)));
        console.log("lossy:" + codes(lossy));
        BytesBuilder bothBad = Core.bytesBuilderConstructor();
        Core.bytesBuilderAppendU8(bothBad, 0);
        Core.bytesBuilderSetU8(bothBad, 5, 300);
    }
}
