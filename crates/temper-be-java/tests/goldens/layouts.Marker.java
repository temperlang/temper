package layouts;

import temper.core.Core;
import temper.core.Core.BytesBuilder;

final class Marker {
    public static final int byteSize = 0;

    public Marker() {}

    public static void encodeTo(Marker value, BytesBuilder out) {}

    public static Marker decode(byte[] bytes, int offset) {
        if (offset < 0 || offset > Core.bytesLength(bytes)) {
            throw new AssertionError("index " + offset + " out of bounds for length " + Core.bytesLength(bytes));
        }
        if (Core.bytesLength(bytes) - offset < 0) {
            truncated();
        }
        return new Marker();
    }

    public static Marker decodeExact(byte[] bytes) {
        if (Core.bytesLength(bytes) > 0) {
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
}
