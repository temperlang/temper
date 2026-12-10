package layouts;

import temper.core.Core;
import temper.core.Core.BytesBuilder;

final class Ihdr {
    public final long width;
    public final long height;
    public final int bitDepth;
    public final int colorType;
    public final int compressionMethod;
    public final int filterMethod;
    public final int interlaceMethod;
    public static final int byteSize = 13;

    public Ihdr(long width, long height, int bitDepth, int colorType, int compressionMethod, int filterMethod, int interlaceMethod) {
        if (width < 0L || width > 4294967295L) {
            throw new AssertionError("value " + Long.toString(width) + " out of range for u32");
        }
        this.width = width;
        if (height < 0L || height > 4294967295L) {
            throw new AssertionError("value " + Long.toString(height) + " out of range for u32");
        }
        this.height = height;
        if (bitDepth < 0 || bitDepth > 255) {
            throw new AssertionError("value " + bitDepth + " out of range for u8");
        }
        this.bitDepth = bitDepth;
        if (colorType < 0 || colorType > 255) {
            throw new AssertionError("value " + colorType + " out of range for u8");
        }
        this.colorType = colorType;
        if (compressionMethod < 0 || compressionMethod > 255) {
            throw new AssertionError("value " + compressionMethod + " out of range for u8");
        }
        this.compressionMethod = compressionMethod;
        if (filterMethod < 0 || filterMethod > 255) {
            throw new AssertionError("value " + filterMethod + " out of range for u8");
        }
        this.filterMethod = filterMethod;
        if (interlaceMethod < 0 || interlaceMethod > 255) {
            throw new AssertionError("value " + interlaceMethod + " out of range for u8");
        }
        this.interlaceMethod = interlaceMethod;
    }

    public static void encodeTo(Ihdr value, BytesBuilder out) {
        Core.bytesBuilderAppendU32Be(out, value.width);
        Core.bytesBuilderAppendU32Be(out, value.height);
        Core.bytesBuilderAppendU8(out, value.bitDepth);
        Core.bytesBuilderAppendU8(out, value.colorType);
        Core.bytesBuilderAppendU8(out, value.compressionMethod);
        Core.bytesBuilderAppendU8(out, value.filterMethod);
        Core.bytesBuilderAppendU8(out, value.interlaceMethod);
    }

    public static Ihdr decode(byte[] bytes, int offset) {
        if (offset < 0 || offset > Core.bytesLength(bytes)) {
            throw new AssertionError("index " + offset + " out of bounds for length " + Core.bytesLength(bytes));
        }
        if (Core.bytesLength(bytes) - offset < 13) {
            truncated();
        }
        long width2 = Core.bytesGetU32Be(bytes, offset);
        long height2 = Core.bytesGetU32Be(bytes, offset + 4);
        int bitDepth2 = Core.bytesGet(bytes, offset + 8);
        int colorType2 = Core.bytesGet(bytes, offset + 9);
        int compressionMethod2 = Core.bytesGet(bytes, offset + 10);
        int filterMethod2 = Core.bytesGet(bytes, offset + 11);
        int interlaceMethod2 = Core.bytesGet(bytes, offset + 12);
        return new Ihdr(width2, height2, bitDepth2, colorType2, compressionMethod2, filterMethod2, interlaceMethod2);
    }

    public static Ihdr decodeExact(byte[] bytes) {
        if (Core.bytesLength(bytes) > 13) {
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

    public long getWidth() {
        return this.width;
    }

    public long getHeight() {
        return this.height;
    }

    public int getBitDepth() {
        return this.bitDepth;
    }

    public int getColorType() {
        return this.colorType;
    }

    public int getCompressionMethod() {
        return this.compressionMethod;
    }

    public int getFilterMethod() {
        return this.filterMethod;
    }

    public int getInterlaceMethod() {
        return this.interlaceMethod;
    }

    public static final class Builder {
        long width;
        boolean width__set;

        public Builder width(long width) {
            width__set = true;
            this.width = width;
            return this;
        }

        long height;
        boolean height__set;

        public Builder height(long height) {
            height__set = true;
            this.height = height;
            return this;
        }

        int bitDepth;
        boolean bitDepth__set;

        public Builder bitDepth(int bitDepth) {
            bitDepth__set = true;
            this.bitDepth = bitDepth;
            return this;
        }

        int colorType;
        boolean colorType__set;

        public Builder colorType(int colorType) {
            colorType__set = true;
            this.colorType = colorType;
            return this;
        }

        int compressionMethod;
        boolean compressionMethod__set;

        public Builder compressionMethod(int compressionMethod) {
            compressionMethod__set = true;
            this.compressionMethod = compressionMethod;
            return this;
        }

        int filterMethod;
        boolean filterMethod__set;

        public Builder filterMethod(int filterMethod) {
            filterMethod__set = true;
            this.filterMethod = filterMethod;
            return this;
        }

        int interlaceMethod;
        boolean interlaceMethod__set;

        public Builder interlaceMethod(int interlaceMethod) {
            interlaceMethod__set = true;
            this.interlaceMethod = interlaceMethod;
            return this;
        }

        public Ihdr build() {
            if (!width__set || !height__set || !bitDepth__set || !colorType__set || !compressionMethod__set || !filterMethod__set || !interlaceMethod__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!width__set) {
                    _message.append(" width");
                }
                if (!height__set) {
                    _message.append(" height");
                }
                if (!bitDepth__set) {
                    _message.append(" bitDepth");
                }
                if (!colorType__set) {
                    _message.append(" colorType");
                }
                if (!compressionMethod__set) {
                    _message.append(" compressionMethod");
                }
                if (!filterMethod__set) {
                    _message.append(" filterMethod");
                }
                if (!interlaceMethod__set) {
                    _message.append(" interlaceMethod");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Ihdr(width, height, bitDepth, colorType, compressionMethod, filterMethod, interlaceMethod);
        }
    }
}
