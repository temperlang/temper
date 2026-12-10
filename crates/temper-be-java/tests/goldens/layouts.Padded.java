package layouts;

import java.util.ArrayList;
import java.util.List;
import temper.core.Core;
import temper.core.Core.BytesBuilder;

final class Padded {
    public final List<Boolean> flags;
    public static final int byteSize = 7;

    public Padded(List<Boolean> flags) {
        if (flags.size() != 2) {
            throw new AssertionError("Padded.flags needs length 2, not " + flags.size());
        }
        this.flags = flags;
    }

    public static void encodeTo(Padded value, BytesBuilder out) {
        {
            int i = 0;
            while (i < 3) {
                Core.bytesBuilderAppendU8(out, 0);
                i = i + 1;
            }
        }
        {
            List<Boolean> list = value.flags;
            int length = list.size();
            int i = 0;
            while (i < length) {
                boolean e = Core.listGet(list, i);
                i = i + 1;
                Core.bytesBuilderAppendU8(out, e ? 1 : 0);
            }
        }
        {
            int i = 0;
            while (i < 2) {
                Core.bytesBuilderAppendU8(out, 0);
                i = i + 1;
            }
        }
    }

    public static Padded decode(byte[] bytes, int offset) {
        if (offset < 0 || offset > Core.bytesLength(bytes)) {
            throw new AssertionError("index " + offset + " out of bounds for length " + Core.bytesLength(bytes));
        }
        if (Core.bytesLength(bytes) - offset < 7) {
            truncated();
        }
        {
            int i2 = 0;
            while (i2 < 3) {
                if (Core.bytesGet(bytes, offset + i2) != 0) {
                    badPadding();
                }
                i2 = i2 + 1;
            }
        }
        List<Boolean> flagsBuilder = new ArrayList<>();
        {
            int i3 = 0;
            while (i3 < 2) {
                int byte_ = Core.bytesGet(bytes, offset + 3 + i3 * 1);
                if (byte_ > 1) {
                    badBoolean();
                }
                boolean item = byte_ == 1;
                flagsBuilder.add(item);
                i3 = i3 + 1;
            }
        }
        List<Boolean> flags2 = List.copyOf(flagsBuilder);
        return new Padded(flags2);
    }

    public static Padded decodeExact(byte[] bytes) {
        if (Core.bytesLength(bytes) > 7) {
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

    static void badBoolean() {
        throw Core.bubble();
    }

    static void badPadding() {
        throw Core.bubble();
    }

    public List<Boolean> getFlags() {
        return this.flags;
    }
}
