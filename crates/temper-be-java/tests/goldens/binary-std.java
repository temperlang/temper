package binary_std;

import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.BytesBuilder;
import temper.core.Core.Console;
import temper.std.binary.BinaryGlobal;
import temper.std.binary.BytesReader;

public final class BinaryStdGlobal {
    private BinaryStdGlobal() {}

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

    static {
        Console console = Core.getConsole(Logger.getLogger("binary_std"));
        {
            int n = 0;
            while (n <= 6) {
                byte[] bytes = Core.bytesSlice(Core.stringToUtf8("foobar"), 0, n);
                String base64 = BinaryGlobal.toBase64(bytes);
                byte[] back;
                try {
                    back = BinaryGlobal.fromBase64(base64);
                } catch (RuntimeException ignored) {
                    back = bytesOf(List.<Integer>of(238));
                }
                String digits = BinaryGlobal.toHex(bytes);
                byte[] again;
                try {
                    again = BinaryGlobal.fromHex(digits);
                } catch (RuntimeException ignored2) {
                    again = bytesOf(List.<Integer>of(238));
                }
                console.log("[" + base64 + "] [" + digits + "] " + Core.bytesEq(back, bytes) + " " + Core.bytesEq(again, bytes));
                n = n + 1;
            }
        }
        byte[] foobar = Core.stringToUtf8("foobar");
        byte[] upper;
        try {
            upper = BinaryGlobal.fromHex("666F6F626172");
        } catch (RuntimeException ignored3) {
            upper = bytesOf(List.<Integer>of());
        }
        console.log(Boolean.toString(Core.bytesEq(upper, foobar)));
        {
            List<String> list = List.<String>of("Zm9v YmFy", "Zg=", "Zg===", "Zm9vYg==Zg==", "Zh==", "Zm8_", "Z");
            int length = list.size();
            int i3 = 0;
            while (i3 < length) {
                String text = Core.listGet(list, i3);
                i3 = i3 + 1;
                String t = text + ": ";
                byte[] t2;
                try {
                    t2 = BinaryGlobal.fromBase64(text);
                } catch (RuntimeException ignored4) {
                    t2 = bytesOf(List.<Integer>of());
                }
                console.log(t + Core.bytesLength(t2));
            }
        }
        byte[] ff = bytesOf(List.<Integer>of(255, 254));
        byte[] urlDecoded;
        try {
            urlDecoded = BinaryGlobal.fromBase64Url("__4");
        } catch (RuntimeException ignored5) {
            urlDecoded = bytesOf(List.<Integer>of());
        }
        byte[] urlPadded;
        try {
            urlPadded = BinaryGlobal.fromBase64Url("__4=");
        } catch (RuntimeException ignored6) {
            urlPadded = bytesOf(List.<Integer>of());
        }
        console.log(BinaryGlobal.toBase64(ff) + " " + BinaryGlobal.toBase64Url(ff) + " " + BinaryGlobal.toHex(urlDecoded) + " " + Core.bytesLength(urlPadded));
        byte[] odd;
        try {
            odd = BinaryGlobal.fromHex("abc");
        } catch (RuntimeException ignored7) {
            odd = bytesOf(List.<Integer>of());
        }
        byte[] spaced;
        try {
            spaced = BinaryGlobal.fromHex("ab cd");
        } catch (RuntimeException ignored8) {
            spaced = bytesOf(List.<Integer>of());
        }
        byte[] mixed;
        try {
            mixed = BinaryGlobal.fromHex("ABcd");
        } catch (RuntimeException ignored9) {
            mixed = bytesOf(List.<Integer>of());
        }
        console.log(Core.bytesLength(odd) + " " + Core.bytesLength(spaced) + " " + BinaryGlobal.toHex(mixed));
        BytesBuilder out = Core.bytesBuilderConstructor();
        BinaryGlobal.appendUleb128(out, 624485L);
        BinaryGlobal.appendUleb128(out, 150L);
        BinaryGlobal.appendUleb128(out, -1L);
        {
            List<Long> list2 = List.<Long>of(0L, -1L, 1L, -2L, 2147483647L, -2147483648L);
            int length2 = list2.size();
            int i4 = 0;
            while (i4 < length2) {
                long v = Core.listGet(list2, i4);
                i4 = i4 + 1;
                BinaryGlobal.appendZigzag(out, v);
            }
        }
        byte[] varints = Core.bytesBuilderToBytes(out);
        console.log(BinaryGlobal.toHex(varints));
        BytesReader reader = new BytesReader(varints);
        long t3;
        try {
            t3 = reader.readUleb128();
        } catch (RuntimeException ignored10) {
            t3 = -9L;
        }
        String t4 = Long.toString(t3) + " ";
        long t5;
        try {
            t5 = reader.readUleb128();
        } catch (RuntimeException ignored11) {
            t5 = -9L;
        }
        String t6 = t4 + Long.toString(t5) + " ";
        long t7;
        try {
            t7 = reader.readUleb128();
        } catch (RuntimeException ignored12) {
            t7 = -9L;
        }
        console.log(t6 + BinaryGlobal.toUnsignedString(t7) + " " + reader.getPosition());
        StringBuilder zigzags = new StringBuilder();
        {
            int i = 0;
            while (i < 6) {
                long t8;
                try {
                    t8 = reader.readZigzag();
                } catch (RuntimeException ignored13) {
                    t8 = -9L;
                }
                zigzags.append(" " + Long.toString(t8));
                i = i + 1;
            }
        }
        console.log("zigzag:" + zigzags.toString() + " " + reader.getRemaining());
        console.log(Long.toString(BinaryGlobal.zigzagEncode(2147483647L)) + " " + Long.toString(BinaryGlobal.zigzagEncode(-2147483648L)) + " " + Long.toString(BinaryGlobal.zigzagDecode(4294967295L)));
        BytesBuilder sixtyFiveBits = Core.bytesBuilderConstructor();
        {
            int i2 = 0;
            while (i2 < 9) {
                Core.bytesBuilderAppendU8(sixtyFiveBits, 128);
                i2 = i2 + 1;
            }
        }
        Core.bytesBuilderAppendU8(sixtyFiveBits, 2);
        BytesReader tooLong = new BytesReader(Core.bytesBuilderToBytes(sixtyFiveBits));
        BytesReader truncated = new BytesReader(bytesOf(List.<Integer>of(1, 229, 142)), 1);
        long t9;
        try {
            t9 = tooLong.readUleb128();
        } catch (RuntimeException ignored14) {
            t9 = -9L;
        }
        String t10 = Long.toString(t9) + " " + tooLong.getPosition() + " ";
        long t11;
        try {
            t11 = truncated.readUleb128();
        } catch (RuntimeException ignored15) {
            t11 = -9L;
        }
        console.log(t10 + Long.toString(t11) + " " + truncated.getPosition());
        BytesReader r = new BytesReader(bytesOf(List.<Integer>of(1, 2, 3, 4, 5)));
        int t12;
        try {
            t12 = r.readU16Be();
        } catch (RuntimeException ignored16) {
            t12 = -1;
        }
        String t13 = t12 + " ";
        int t14;
        try {
            t14 = r.readU16Le();
        } catch (RuntimeException ignored17) {
            t14 = -1;
        }
        String t15 = t13 + t14 + " ";
        int t16;
        try {
            t16 = r.readU16Be();
        } catch (RuntimeException ignored18) {
            t16 = -1;
        }
        String t17 = t15 + t16 + " " + r.getPosition() + " " + r.getRemaining() + " ";
        byte[] t18;
        try {
            t18 = r.readBytes(1);
        } catch (RuntimeException ignored19) {
            t18 = bytesOf(List.<Integer>of());
        }
        console.log(t17 + BinaryGlobal.toHex(t18) + " " + r.getRemaining());
        console.log(BinaryGlobal.toUnsignedString(-1L) + " " + BinaryGlobal.compareUnsigned(-1L, 1L) + " " + BinaryGlobal.compareUnsigned(1L, -1L) + " " + BinaryGlobal.compareUnsigned(-2L, -2L));
        long tenth;
        try {
            tenth = BinaryGlobal.divUnsigned(-1L, 10L);
        } catch (RuntimeException ignored20) {
            tenth = 0L;
        }
        long lastDigit;
        try {
            lastDigit = BinaryGlobal.remUnsigned(-1L, 10L);
        } catch (RuntimeException ignored21) {
            lastDigit = 0L;
        }
        long byHuge;
        try {
            byHuge = BinaryGlobal.divUnsigned(-1L, -2L);
        } catch (RuntimeException ignored22) {
            byHuge = 0L;
        }
        long smallByHuge;
        try {
            smallByHuge = BinaryGlobal.divUnsigned(5L, -2L);
        } catch (RuntimeException ignored23) {
            smallByHuge = 0L;
        }
        console.log(Long.toString(tenth) + " " + Long.toString(lastDigit) + " " + Long.toString(byHuge) + " " + Long.toString(smallByHuge));
    }
}
