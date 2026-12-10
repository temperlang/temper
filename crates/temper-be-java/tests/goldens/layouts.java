package layouts;

import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.BytesBuilder;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class LayoutsGlobal {
    private LayoutsGlobal() {}

    static final byte[] shapeBytes;
    static final byte[] wasmMagic;
    static final byte[] paddedBytes;

    static String hex(byte[] b) {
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

    static byte[] bytesOf(List<Integer> values) {
        BytesBuilder b = Core.bytesBuilderConstructor();
        {
            int length = values.size();
            int i = 0;
            while (i < length) {
                int v = Core.listGet(values, i);
                i = i + 1;
                Core.bytesBuilderAppendU8(b, v);
            }
        }
        return Core.bytesBuilderToBytes(b);
    }

    static String tryShape(byte[] b) {
        @Nullable Shape decoded;
        try {
            decoded = Shape.decode(b, 0);
        } catch (RuntimeException ignored) {
            decoded = null;
        }
        if (decoded == null) {
            return "failed";
        } else {
            return hex(decoded.encode());
        }
    }

    static byte[] changed(int at, int value) {
        BytesBuilder b = Core.bytesBuilderConstructor();
        Core.bytesBuilderAppend(b, shapeBytes);
        Core.bytesBuilderSetU8(b, at, value);
        return Core.bytesBuilderToBytes(b);
    }

    static byte[] ihdrByHand(Ihdr h) {
        BytesBuilder out = Core.bytesBuilderConstructor();
        Core.bytesBuilderAppendU32Be(out, h.width);
        Core.bytesBuilderAppendU32Be(out, h.height);
        Core.bytesBuilderAppendU8(out, h.bitDepth);
        Core.bytesBuilderAppendU8(out, h.colorType);
        Core.bytesBuilderAppendU8(out, h.compressionMethod);
        Core.bytesBuilderAppendU8(out, h.filterMethod);
        Core.bytesBuilderAppendU8(out, h.interlaceMethod);
        return Core.bytesBuilderToBytes(out);
    }

    static boolean isWasm(byte[] b) {
        if (Core.bytesLength(b) >= WasmPreamble.byteSize) {
            WasmPreamble t;
            try {
                t = WasmPreamble.decode(b, 0);
            } catch (RuntimeException ignored) {
                throw new AssertionError("panic");
            }
            return Core.bytesEq(t.magic, wasmMagic);
        } else {
            return false;
        }
    }

    static String paddedChanged(int at) {
        BytesBuilder b = Core.bytesBuilderConstructor();
        Core.bytesBuilderAppend(b, paddedBytes);
        Core.bytesBuilderSetU8(b, at, 9);
        @Nullable Padded decoded;
        try {
            decoded = Padded.decode(Core.bytesBuilderToBytes(b), 0);
        } catch (RuntimeException ignored) {
            decoded = null;
        }
        if (decoded == null) {
            return "failed";
        } else {
            return hex(decoded.encode());
        }
    }

    static void initStatics() {}

    static {
        Console console = Core.getConsole(Logger.getLogger("layouts"));
        Ints ints = new Ints(255, -128, 65535, -2, -1, 258, 4294967295L, 16909060L);
        byte[] intBytes = ints.encode();
        console.log("Ints " + Ints.byteSize + ": " + hex(intBytes));
        Ints intsBack;
        try {
            intsBack = Ints.decodeExact(intBytes);
        } catch (RuntimeException ignored) {
            throw new AssertionError("panic");
        }
        console.log(intsBack.a + " " + intsBack.b + " " + intsBack.c + " " + intsBack.d + " " + intsBack.e + " " + intsBack.f + " " + Long.toString(intsBack.g) + " " + Long.toString(intsBack.h));
        double two = 2.0;
        double largest = (two - Math.pow(two, -23.0)) * Math.pow(two, 127.0);
        long int64Min = -9223372036854775807L - 1L;
        Wide wide = new Wide(int64Min, -1L, 0.3333333333333333, 1.5, List.<Double>of(largest + Math.pow(two, 102.0), -0.0));
        byte[] wideBytes = wide.encode();
        console.log("Wide " + Wide.byteSize + ": " + hex(wideBytes));
        double top = Core.listGet(wide.e, 0);
        console.log(Long.toString(wide.a) + " " + Long.toString(wide.b) + " " + Core.float64ToString(wide.c) + " " + (Double.compare(wide.c, 0.3333333333333333) == 0) + " " + (Double.compare(top, largest) == 0));
        Wide wideBack;
        try {
            wideBack = Wide.decodeExact(wideBytes);
        } catch (RuntimeException ignored2) {
            throw new AssertionError("panic");
        }
        console.log((wideBack.a == wide.a) + " " + Long.toString(wideBack.b) + " " + (Double.compare(wideBack.c, wide.c) == 0) + " " + Core.float64ToString(wideBack.d) + " " + (Double.compare(Core.listGet(wideBack.e, 0), Core.listGet(wide.e, 0)) == 0) + " " + Core.float64ToString(Core.listGet(wideBack.e, 1)));
        BytesBuilder nans = Core.bytesBuilderConstructor();
        Core.bytesBuilderAppendI64Le(nans, 0L);
        Core.bytesBuilderAppendI64Le(nans, 0L);
        Core.bytesBuilderAppendU32Le(nans, 2143289345L);
        Core.bytesBuilderAppendI64Be(nans, 9218868437227405313L);
        Core.bytesBuilderAppendU32Be(nans, 2143289345L);
        Core.bytesBuilderAppendU32Be(nans, 0L);
        byte[] nanBytes = Core.bytesBuilderToBytes(nans);
        Wide nanWide;
        try {
            nanWide = Wide.decodeExact(nanBytes);
        } catch (RuntimeException ignored3) {
            throw new AssertionError("panic");
        }
        console.log(Core.float64ToString(nanWide.c) + " " + Core.float64ToString(nanWide.d) + " " + Core.float64ToString(Core.listGet(nanWide.e, 0)));
        console.log(hex(nanBytes));
        console.log(hex(nanWide.encode()));
        console.log(hex(new Wide(0L, 0L, Double.NaN, Double.NaN, List.<Double>of(Double.NaN, 0.0)).encode()));
        Shape.byteSize = 18 + Point.byteSize * 3;
        Shape shape = new Shape(true, 258, new Point(-1, 2), List.<Point>of(new Point(1, 0), new Point(0, -2)), bytesOf(List.<Integer>of(65, 66, 67)), List.<Integer>of(1, 256, 65535), List.<Boolean>of(false, true));
        shapeBytes = shape.encode();
        console.log("Shape " + Shape.byteSize + ": " + hex(shapeBytes));
        Shape shapeBack;
        try {
            shapeBack = Shape.decode(shapeBytes, 0);
        } catch (RuntimeException ignored4) {
            throw new AssertionError("panic");
        }
        console.log(shapeBack.closed + " " + shapeBack.id + " " + shapeBack.origin.x + "," + shapeBack.origin.y + " " + Core.listGet(shapeBack.corners, 1).y + " " + hex(shapeBack.tag) + " " + Core.listGet(shapeBack.weights, 2) + " " + Core.listGet(shapeBack.flags, 1));
        console.log("again: " + Core.bytesEq(shapeBack.encode(), shapeBytes));
        Point point;
        try {
            point = Point.decode(bytesOf(List.<Integer>of(9, 9, 1, 0, 2, 0)), 2);
        } catch (RuntimeException ignored5) {
            throw new AssertionError("panic");
        }
        console.log("point at 2: " + point.x + "," + point.y);
        console.log("short: " + tryShape(Core.bytesSlice(shapeBytes, 0, 29)));
        String t;
        try {
            Point.decode(intBytes, Core.bytesLength(intBytes));
            t = "decoded";
        } catch (RuntimeException ignored6) {
            t = "failed";
        }
        console.log("at the end: " + t);
        console.log("bad Boolean: " + tryShape(changed(0, 2)));
        console.log("checked padding: " + tryShape(changed(5, 1)));
        console.log("checked trailing padding: " + tryShape(changed(29, 1)));
        console.log("unchecked padding: " + tryShape(changed(1, 7)));
        byte[] longer = bytesOf(List.<Integer>of(1, 2, 3, 4, 5));
        String t2;
        try {
            Point.decodeExact(longer);
            t2 = "decoded";
        } catch (RuntimeException ignored7) {
            t2 = "failed";
        }
        console.log("exact, extra byte: " + t2);
        Point t3;
        try {
            t3 = Point.decode(longer, 0);
        } catch (RuntimeException ignored8) {
            throw new AssertionError("panic");
        }
        console.log("prefix of longer: " + t3.y);
        String t4 = "no bytes, at the end: " + Marker.byteSize + " ";
        String t5;
        try {
            Marker.decode(intBytes, Core.bytesLength(intBytes));
            t5 = "decoded";
        } catch (RuntimeException ignored9) {
            t5 = "failed";
        }
        console.log(t4 + t5);
        byte[] chunk = bytesOf(List.<Integer>of(0, 0, 0, 64, 0, 0, 0, 78, 8, 6, 0, 0, 0));
        Ihdr ihdr;
        try {
            ihdr = Ihdr.decodeExact(chunk);
        } catch (RuntimeException ignored10) {
            throw new AssertionError("panic");
        }
        console.log("IHDR " + Ihdr.byteSize + ": " + Long.toString(ihdr.width) + " x " + Long.toString(ihdr.height) + ", depth " + ihdr.bitDepth + ", color type " + ihdr.colorType + ", interlace " + ihdr.interlaceMethod);
        console.log(hex(ihdr.encode()) + " " + Core.bytesEq(ihdr.encode(), ihdrByHand(ihdr)) + " " + Core.bytesEq(ihdr.encode(), chunk));
        wasmMagic = bytesOf(List.<Integer>of(0, 97, 115, 109));
        byte[] module_ = bytesOf(List.<Integer>of(0, 97, 115, 109, 1, 0, 0, 0, 1, 4));
        WasmPreamble preamble;
        try {
            preamble = WasmPreamble.decode(module_, 0);
        } catch (RuntimeException ignored11) {
            throw new AssertionError("panic");
        }
        console.log("wasm " + isWasm(module_) + " " + isWasm(chunk) + " version " + Long.toString(preamble.version));
        console.log(hex(new WasmPreamble(preamble.magic, 1L).encode()));
        Before.byteSize = 1 + After.byteSize;
        Before before = new Before(1, new After(2));
        Before beforeBack;
        try {
            beforeBack = Before.decodeExact(before.encode());
        } catch (RuntimeException ignored12) {
            throw new AssertionError("panic");
        }
        console.log("Before " + Before.byteSize + ": " + hex(before.encode()) + " " + beforeBack.after.n);
        Padded padded = new Padded(List.<Boolean>of(true, false));
        paddedBytes = padded.encode();
        console.log("Padded " + Padded.byteSize + ": " + hex(paddedBytes));
        console.log("wide checked padding: " + paddedChanged(2));
        console.log("bad Boolean in a list: " + paddedChanged(4));
        console.log("unchecked trailing padding: " + paddedChanged(6));
        Ihdr tooWide = new Ihdr(4294967296L, 78L, 8, 6, 0, 0, 0);
        console.log("made " + Long.toString(tooWide.width));
    }
}
