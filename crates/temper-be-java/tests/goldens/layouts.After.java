package layouts;

import temper.core.Core;
import temper.core.Core.BytesBuilder;

final class After {
    public final int n;
    public static final int byteSize = 2;

    public After(int n) {
        if (n < 0 || n > 65535) {
            throw new AssertionError("value " + n + " out of range for u16");
        }
        this.n = n;
    }

    public static void encodeTo(After value, BytesBuilder out) {
        Core.bytesBuilderAppendU16Be(out, value.n);
    }

    public static After decode(byte[] bytes, int offset) {
        if (offset < 0 || offset > Core.bytesLength(bytes)) {
            throw new AssertionError("index " + offset + " out of bounds for length " + Core.bytesLength(bytes));
        }
        if (Core.bytesLength(bytes) - offset < 2) {
            truncated();
        }
        int n2 = Core.bytesGetU16Be(bytes, offset);
        return new After(n2);
    }

    public static After decodeExact(byte[] bytes) {
        if (Core.bytesLength(bytes) > 2) {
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

    public int getN() {
        return this.n;
    }
}
