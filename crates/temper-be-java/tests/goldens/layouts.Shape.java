package layouts;

import java.util.ArrayList;
import java.util.List;
import temper.core.Core;
import temper.core.Core.BytesBuilder;
import temper.core.Nullable;

final class Shape {
    public final boolean closed;
    public final int id;
    public final Point origin;
    public final List<Point> corners;
    public final byte[] tag;
    public final List<Integer> weights;
    public final List<Boolean> flags;
    public static int byteSize;

    public Shape(boolean closed, int id, Point origin, List<Point> corners, byte[] tag, List<Integer> weights, List<Boolean> flags) {
        this.closed = closed;
        if (id < 0 || id > 65535) {
            throw new AssertionError("value " + id + " out of range for u16");
        }
        this.id = id;
        this.origin = origin;
        if (corners.size() != 2) {
            throw new AssertionError("Shape.corners needs length 2, not " + corners.size());
        }
        this.corners = corners;
        if (Core.bytesLength(tag) != 3) {
            throw new AssertionError("Shape.tag needs length 3, not " + Core.bytesLength(tag));
        }
        this.tag = tag;
        if (weights.size() != 3) {
            throw new AssertionError("Shape.weights needs length 3, not " + weights.size());
        }
        {
            int length = weights.size();
            int i = 0;
            while (i < length) {
                int e2 = Core.listGet(weights, i);
                i = i + 1;
                if (e2 < 0 || e2 > 65535) {
                    throw new AssertionError("value " + e2 + " out of range for u16");
                }
            }
        }
        this.weights = weights;
        if (flags.size() != 2) {
            throw new AssertionError("Shape.flags needs length 2, not " + flags.size());
        }
        this.flags = flags;
    }

    public static void encodeTo(Shape value, BytesBuilder out) {
        Core.bytesBuilderAppendU8(out, value.closed ? 1 : 0);
        {
            int i = 0;
            while (i < 2) {
                Core.bytesBuilderAppendU8(out, 0);
                i = i + 1;
            }
        }
        Core.bytesBuilderAppendU16Be(out, value.id);
        Core.bytesBuilderAppendU8(out, 0);
        Point.encodeTo(value.origin, out);
        {
            List<Point> list = value.corners;
            int length = list.size();
            int i = 0;
            while (i < length) {
                Point e = Core.listGet(list, i);
                i = i + 1;
                Point.encodeTo(e, out);
            }
        }
        Core.bytesBuilderAppend(out, value.tag);
        {
            List<Integer> list = value.weights;
            int length = list.size();
            int i = 0;
            while (i < length) {
                int e2 = Core.listGet(list, i);
                i = i + 1;
                Core.bytesBuilderAppendU16Le(out, e2);
            }
        }
        {
            List<Boolean> list = value.flags;
            int length = list.size();
            int i = 0;
            while (i < length) {
                boolean e3 = Core.listGet(list, i);
                i = i + 1;
                Core.bytesBuilderAppendU8(out, e3 ? 1 : 0);
            }
        }
        Core.bytesBuilderAppendU8(out, 0);
    }

    public static Shape decode(byte[] bytes, int offset) {
        if (offset < 0) {
            throw new AssertionError("index " + offset + " out of bounds for length " + Core.bytesLength(bytes));
        }
        if (Core.bytesLength(bytes) - offset < Shape.byteSize) {
            truncated();
        }
        int byte_ = Core.bytesGet(bytes, offset);
        if (byte_ > 1) {
            badBoolean();
        }
        boolean closed2 = byte_ == 1;
        int id2 = Core.bytesGetU16Be(bytes, offset + 3);
        if (Core.bytesGet(bytes, offset + 5) != 0) {
            badPadding();
        }
        Point origin2 = Point.decode(bytes, offset + 6);
        List<Point> cornersBuilder = new ArrayList<>();
        {
            int i2 = 0;
            while (i2 < 2) {
                Point item = Point.decode(bytes, offset + 6 + Point.byteSize + i2 * Point.byteSize);
                cornersBuilder.add(item);
                i2 = i2 + 1;
            }
        }
        List<Point> corners2 = List.copyOf(cornersBuilder);
        byte[] tag2 = Core.bytesSlice(bytes, offset + 6 + Point.byteSize * 3, offset + 6 + Point.byteSize * 3 + 3);
        List<Integer> weightsBuilder = new ArrayList<>();
        {
            int i3 = 0;
            while (i3 < 3) {
                int item2 = Core.bytesGetU16Le(bytes, offset + 9 + Point.byteSize * 3 + i3 * 2);
                weightsBuilder.add(item2);
                i3 = i3 + 1;
            }
        }
        List<Integer> weights2 = List.copyOf(weightsBuilder);
        List<Boolean> flagsBuilder = new ArrayList<>();
        {
            int i4 = 0;
            while (i4 < 2) {
                int byte2 = Core.bytesGet(bytes, offset + 15 + Point.byteSize * 3 + i4 * 1);
                if (byte2 > 1) {
                    badBoolean();
                }
                boolean item3 = byte2 == 1;
                flagsBuilder.add(item3);
                i4 = i4 + 1;
            }
        }
        List<Boolean> flags2 = List.copyOf(flagsBuilder);
        if (Core.bytesGet(bytes, offset + 17 + Point.byteSize * 3) != 0) {
            badPadding();
        }
        return new Shape(closed2, id2, origin2, corners2, tag2, weights2, flags2);
    }

    public static Shape decodeExact(byte[] bytes) {
        if (Core.bytesLength(bytes) > Shape.byteSize) {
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

    public boolean isClosed() {
        return this.closed;
    }

    public int getId() {
        return this.id;
    }

    public Point getOrigin() {
        return this.origin;
    }

    public List<Point> getCorners() {
        return this.corners;
    }

    public byte[] getTag() {
        return this.tag;
    }

    public List<Integer> getWeights() {
        return this.weights;
    }

    public List<Boolean> getFlags() {
        return this.flags;
    }

    static {
        LayoutsGlobal.initStatics();
    }

    public static final class Builder {
        boolean closed;
        boolean closed__set;

        public Builder closed(boolean closed) {
            closed__set = true;
            this.closed = closed;
            return this;
        }

        int id;
        boolean id__set;

        public Builder id(int id) {
            id__set = true;
            this.id = id;
            return this;
        }

        @Nullable Point origin;

        public Builder origin(Point origin) {
            this.origin = origin;
            return this;
        }

        @Nullable List<Point> corners;

        public Builder corners(List<Point> corners) {
            this.corners = corners;
            return this;
        }

        @Nullable byte[] tag;

        public Builder tag(byte[] tag) {
            this.tag = tag;
            return this;
        }

        @Nullable List<Integer> weights;

        public Builder weights(List<Integer> weights) {
            this.weights = weights;
            return this;
        }

        @Nullable List<Boolean> flags;

        public Builder flags(List<Boolean> flags) {
            this.flags = flags;
            return this;
        }

        public Shape build() {
            if (!closed__set || !id__set || origin == null || corners == null || tag == null || weights == null || flags == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!closed__set) {
                    _message.append(" closed");
                }
                if (!id__set) {
                    _message.append(" id");
                }
                if (origin == null) {
                    _message.append(" origin");
                }
                if (corners == null) {
                    _message.append(" corners");
                }
                if (tag == null) {
                    _message.append(" tag");
                }
                if (weights == null) {
                    _message.append(" weights");
                }
                if (flags == null) {
                    _message.append(" flags");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Shape(closed, id, origin, corners, tag, weights, flags);
        }
    }
}
