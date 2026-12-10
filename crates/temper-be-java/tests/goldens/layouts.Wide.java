package layouts;

import java.util.ArrayList;
import java.util.List;
import temper.core.Core;
import temper.core.Core.BytesBuilder;
import temper.core.Nullable;

final class Wide {
    public final long a;
    public final long b;
    public final double c;
    public final double d;
    public final List<Double> e;
    public static final int byteSize = 36;

    public Wide(long a, long b, double c, double d, List<Double> e) {
        this.a = a;
        this.b = b;
        double rounded = Core.float64RoundToFloat32(c);
        if (Double.compare(rounded, 3.4028234663852886e38) > 0 && Double.compare(c, rounded) < 0) {
            throw new AssertionError("value " + Core.float64ToString(c) + " out of range for f32");
        }
        if (Double.compare(rounded, -3.4028234663852886e38) < 0 && Double.compare(c, rounded) > 0) {
            throw new AssertionError("value " + Core.float64ToString(c) + " out of range for f32");
        }
        this.c = rounded;
        this.d = d;
        if (e.size() != 2) {
            throw new AssertionError("Wide.e needs length 2, not " + e.size());
        }
        {
            int length = e.size();
            int i = 0;
            while (i < length) {
                double e2_2 = Core.listGet(e, i);
                i = i + 1;
                double rounded2 = Core.float64RoundToFloat32(e2_2);
                if (Double.compare(rounded2, 3.4028234663852886e38) > 0 && Double.compare(e2_2, rounded2) < 0) {
                    throw new AssertionError("value " + Core.float64ToString(e2_2) + " out of range for f32");
                }
                if (Double.compare(rounded2, -3.4028234663852886e38) < 0 && Double.compare(e2_2, rounded2) > 0) {
                    throw new AssertionError("value " + Core.float64ToString(e2_2) + " out of range for f32");
                }
            }
        }
        this.e = Core.listMapDoubleToDouble(e, e2 -> Core.float64RoundToFloat32(e2));
    }

    public static void encodeTo(Wide value, BytesBuilder out) {
        Core.bytesBuilderAppendI64Le(out, value.a);
        Core.bytesBuilderAppendI64Le(out, value.b);
        Core.bytesBuilderAppendF32Le(out, value.c);
        Core.bytesBuilderAppendF64Be(out, value.d);
        {
            List<Double> list = value.e;
            int length = list.size();
            int i = 0;
            while (i < length) {
                double e2 = Core.listGet(list, i);
                i = i + 1;
                Core.bytesBuilderAppendF32Be(out, e2);
            }
        }
    }

    public static Wide decode(byte[] bytes, int offset) {
        if (offset < 0) {
            throw new AssertionError("index " + offset + " out of bounds for length " + Core.bytesLength(bytes));
        }
        if (Core.bytesLength(bytes) - offset < 36) {
            truncated();
        }
        long a2 = Core.bytesGetI64Le(bytes, offset);
        long b2 = Core.bytesGetI64Le(bytes, offset + 8);
        double c2 = Core.bytesGetF32Le(bytes, offset + 16);
        double d2 = Core.bytesGetF64Be(bytes, offset + 20);
        List<Double> eBuilder = new ArrayList<>();
        {
            int i2 = 0;
            while (i2 < 2) {
                double item = Core.bytesGetF32Be(bytes, offset + 28 + i2 * 4);
                eBuilder.add(item);
                i2 = i2 + 1;
            }
        }
        List<Double> e2 = List.copyOf(eBuilder);
        return new Wide(a2, b2, c2, d2, e2);
    }

    public static Wide decodeExact(byte[] bytes) {
        if (Core.bytesLength(bytes) > 36) {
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

    public long getA() {
        return this.a;
    }

    public long getB() {
        return this.b;
    }

    public double getC() {
        return this.c;
    }

    public double getD() {
        return this.d;
    }

    public List<Double> getE() {
        return this.e;
    }

    public static final class Builder {
        long a;
        boolean a__set;

        public Builder a(long a) {
            a__set = true;
            this.a = a;
            return this;
        }

        long b;
        boolean b__set;

        public Builder b(long b) {
            b__set = true;
            this.b = b;
            return this;
        }

        double c;
        boolean c__set;

        public Builder c(double c) {
            c__set = true;
            this.c = c;
            return this;
        }

        double d;
        boolean d__set;

        public Builder d(double d) {
            d__set = true;
            this.d = d;
            return this;
        }

        @Nullable List<Double> e;

        public Builder e(List<Double> e) {
            this.e = e;
            return this;
        }

        public Wide build() {
            if (!a__set || !b__set || !c__set || !d__set || e == null) {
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
                if (e == null) {
                    _message.append(" e");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Wide(a, b, c, d, e);
        }
    }
}
