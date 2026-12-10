package layouts;

import temper.core.Core;
import temper.core.Core.BytesBuilder;

final class Ints {
    public final int a;
    public final int b;
    public final int c;
    public final int d;
    public final int e;
    public final int f;
    public final long g;
    public final long h;
    public static final int byteSize = 22;

    public Ints(int a, int b, int c, int d, int e, int f, long g, long h) {
        if (a < 0 || a > 255) {
            throw new AssertionError("value " + a + " out of range for u8");
        }
        this.a = a;
        if (b < -128 || b > 127) {
            throw new AssertionError("value " + b + " out of range for i8");
        }
        this.b = b;
        if (c < 0 || c > 65535) {
            throw new AssertionError("value " + c + " out of range for u16");
        }
        this.c = c;
        if (d < -32768 || d > 32767) {
            throw new AssertionError("value " + d + " out of range for i16");
        }
        this.d = d;
        this.e = e;
        this.f = f;
        if (g < 0L || g > 4294967295L) {
            throw new AssertionError("value " + Long.toString(g) + " out of range for u32");
        }
        this.g = g;
        if (h < 0L || h > 4294967295L) {
            throw new AssertionError("value " + Long.toString(h) + " out of range for u32");
        }
        this.h = h;
    }

    public static void encodeTo(Ints value, BytesBuilder out) {
        Core.bytesBuilderAppendU8(out, value.a);
        Core.bytesBuilderAppendI8(out, value.b);
        Core.bytesBuilderAppendU16Be(out, value.c);
        Core.bytesBuilderAppendI16Le(out, value.d);
        Core.bytesBuilderAppendI32Be(out, value.e);
        Core.bytesBuilderAppendI32Le(out, value.f);
        Core.bytesBuilderAppendU32Be(out, value.g);
        Core.bytesBuilderAppendU32Le(out, value.h);
    }

    public static Ints decode(byte[] bytes, int offset) {
        if (offset < 0 || offset > Core.bytesLength(bytes)) {
            throw new AssertionError("index " + offset + " out of bounds for length " + Core.bytesLength(bytes));
        }
        if (Core.bytesLength(bytes) - offset < 22) {
            truncated();
        }
        int a2 = Core.bytesGet(bytes, offset);
        int b2 = Core.bytesGetI8(bytes, offset + 1);
        int c2 = Core.bytesGetU16Be(bytes, offset + 2);
        int d2 = Core.bytesGetI16Le(bytes, offset + 4);
        int e2 = Core.bytesGetI32Be(bytes, offset + 6);
        int f2 = Core.bytesGetI32Le(bytes, offset + 10);
        long g2 = Core.bytesGetU32Be(bytes, offset + 14);
        long h2 = Core.bytesGetU32Le(bytes, offset + 18);
        return new Ints(a2, b2, c2, d2, e2, f2, g2, h2);
    }

    public static Ints decodeExact(byte[] bytes) {
        if (Core.bytesLength(bytes) > 22) {
            extraBytes();
        }
        return decode(bytes, 0);
    }

    public byte[] encode() {
        BytesBuilder out = Core.bytesBuilderConstructor();
        encodeTo(this, out);
        return Core.bytesBuilderToBytes(out);
    }

    static void truncated() {
        throw Core.bubble();
    }

    static void extraBytes() {
        throw Core.bubble();
    }

    public int getA() {
        return this.a;
    }

    public int getB() {
        return this.b;
    }

    public int getC() {
        return this.c;
    }

    public int getD() {
        return this.d;
    }

    public int getE() {
        return this.e;
    }

    public int getF() {
        return this.f;
    }

    public long getG() {
        return this.g;
    }

    public long getH() {
        return this.h;
    }

    public static final class Builder {
        int a;
        boolean a__set;

        public Builder a(int a) {
            a__set = true;
            this.a = a;
            return this;
        }

        int b;
        boolean b__set;

        public Builder b(int b) {
            b__set = true;
            this.b = b;
            return this;
        }

        int c;
        boolean c__set;

        public Builder c(int c) {
            c__set = true;
            this.c = c;
            return this;
        }

        int d;
        boolean d__set;

        public Builder d(int d) {
            d__set = true;
            this.d = d;
            return this;
        }

        int e;
        boolean e__set;

        public Builder e(int e) {
            e__set = true;
            this.e = e;
            return this;
        }

        int f;
        boolean f__set;

        public Builder f(int f) {
            f__set = true;
            this.f = f;
            return this;
        }

        long g;
        boolean g__set;

        public Builder g(long g) {
            g__set = true;
            this.g = g;
            return this;
        }

        long h;
        boolean h__set;

        public Builder h(long h) {
            h__set = true;
            this.h = h;
            return this;
        }

        public Ints build() {
            if (!a__set || !b__set || !c__set || !d__set || !e__set || !f__set || !g__set || !h__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!a__set) {
                    _message.append(" a");
                }
                if (!b__set) {
                    _message.append(" b");
                }
                if (!c__set) {
                    _message.append(" c");
                }
                if (!d__set) {
                    _message.append(" d");
                }
                if (!e__set) {
                    _message.append(" e");
                }
                if (!f__set) {
                    _message.append(" f");
                }
                if (!g__set) {
                    _message.append(" g");
                }
                if (!h__set) {
                    _message.append(" h");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Ints(a, b, c, d, e, f, g, h);
        }
    }
}
