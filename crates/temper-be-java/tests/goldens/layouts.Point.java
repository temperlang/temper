package layouts;

import temper.core.Core;
import temper.core.Core.BytesBuilder;

final class Point {
    public final int x;
    public final int y;
    public static final int byteSize = 4;

    public Point(int x, int y) {
        if (x < -32768 || x > 32767) {
            throw new AssertionError("value " + x + " out of range for i16");
        }
        this.x = x;
        if (y < -32768 || y > 32767) {
            throw new AssertionError("value " + y + " out of range for i16");
        }
        this.y = y;
    }

    public static void encodeTo(Point value, BytesBuilder out) {
        Core.bytesBuilderAppendI16Le(out, value.x);
        Core.bytesBuilderAppendI16Le(out, value.y);
    }

    public static Point decode(byte[] bytes, int offset) {
        if (offset < 0 || offset > Core.bytesLength(bytes)) {
            throw new AssertionError("index " + offset + " out of bounds for length " + Core.bytesLength(bytes));
        }
        if (Core.bytesLength(bytes) - offset < 4) {
            truncated();
        }
        int x2 = Core.bytesGetI16Le(bytes, offset);
        int y2 = Core.bytesGetI16Le(bytes, offset + 2);
        return new Point(x2, y2);
    }

    public static Point decodeExact(byte[] bytes) {
        if (Core.bytesLength(bytes) > 4) {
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

    public int getX() {
        return this.x;
    }

    public int getY() {
        return this.y;
    }

    public static final class Builder {
        int x;
        boolean x__set;

        public Builder x(int x) {
            x__set = true;
            this.x = x;
            return this;
        }

        int y;
        boolean y__set;

        public Builder y(int y) {
            y__set = true;
            this.y = y;
            return this;
        }

        public Point build() {
            if (!x__set || !y__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!x__set) {
                    _message.append(" x");
                }
                if (!y__set) {
                    _message.append(" y");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Point(x, y);
        }
    }
}
