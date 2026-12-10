package layouts;

import temper.core.Core;
import temper.core.Core.BytesBuilder;
import temper.core.Nullable;

final class WasmPreamble {
    public final byte[] magic;
    public final long version;
    public static final int byteSize = 8;

    public WasmPreamble(byte[] magic, long version) {
        if (Core.bytesLength(magic) != 4) {
            throw new AssertionError("WasmPreamble.magic needs length 4, not " + Core.bytesLength(magic));
        }
        this.magic = magic;
        if (version < 0L || version > 4294967295L) {
            throw new AssertionError("value " + Long.toString(version) + " out of range for u32");
        }
        this.version = version;
    }

    public static void encodeTo(WasmPreamble value, BytesBuilder out) {
        Core.bytesBuilderAppend(out, value.magic);
        Core.bytesBuilderAppendU32Le(out, value.version);
    }

    public static WasmPreamble decode(byte[] bytes, int offset) {
        if (offset < 0) {
            throw new AssertionError("index " + offset + " out of bounds for length " + Core.bytesLength(bytes));
        }
        if (Core.bytesLength(bytes) - offset < 8) {
            truncated();
        }
        byte[] magic2 = Core.bytesSlice(bytes, offset, offset + 4);
        long version2 = Core.bytesGetU32Le(bytes, offset + 4);
        return new WasmPreamble(magic2, version2);
    }

    public static WasmPreamble decodeExact(byte[] bytes) {
        if (Core.bytesLength(bytes) > 8) {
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

    public byte[] getMagic() {
        return this.magic;
    }

    public long getVersion() {
        return this.version;
    }

    public static final class Builder {
        @Nullable byte[] magic;

        public Builder magic(byte[] magic) {
            this.magic = magic;
            return this;
        }

        long version;
        boolean version__set;

        public Builder version(long version) {
            version__set = true;
            this.version = version;
            return this;
        }

        public WasmPreamble build() {
            if (magic == null || !version__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (magic == null) {
                    _message.append(" magic");
                }
                if (!version__set) {
                    _message.append(" version");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new WasmPreamble(magic, version);
        }
    }
}
