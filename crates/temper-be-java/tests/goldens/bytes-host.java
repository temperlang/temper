package bytes_host;

import java.util.List;
import java.util.function.IntSupplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class BytesHostGlobal {
    private BytesHostGlobal() {}

    static volatile byte[] kept;
    static volatile List<byte[]> keptList;

    static int utf8SequenceLength(byte[] bytes, int at) {
        int lead = Core.bytesGet(bytes, at);
        if (lead < 128) {
            return 1;
        }
        int length;
        int low = 128;
        int high = 191;
        if (194 <= lead && lead <= 223) {
            length = 2;
        } else if (224 <= lead && lead <= 239) {
            length = 3;
            if (lead == 224) {
                low = 160;
            } else if (lead == 237) {
                high = 159;
            }
        } else if (240 <= lead && lead <= 244) {
            length = 4;
            if (lead == 240) {
                low = 144;
            } else if (lead == 244) {
                high = 143;
            }
        } else {
            return -1;
        }
        int available = Core.bytesLength(bytes) - at;
        if (available < 2) {
            return -1;
        }
        int second = Core.bytesGet(bytes, at + 1);
        if (second < low || second > high) {
            return -1;
        }
        if (length == 2) {
            return 2;
        }
        if (available < 3) {
            return -2;
        }
        int third = Core.bytesGet(bytes, at + 2);
        if (third < 128 || third > 191) {
            return -2;
        }
        if (length == 3) {
            return 3;
        }
        if (available < 4) {
            return -3;
        }
        int fourth = Core.bytesGet(bytes, at + 3);
        if (fourth < 128 || fourth > 191) {
            return -3;
        }
        return 4;
    }

    static int utf8ValidUntil(byte[] bytes, int begin) {
        int end = Core.bytesLength(bytes);
        int at = begin;
        while (at < end) {
            if (Core.bytesGet(bytes, at) < 128) {
                at = at + 1;
            } else {
                int length = utf8SequenceLength(bytes, at);
                if (length < 0) {
                    return at;
                }
                at = at + length;
            }
        }
        return end;
    }

    static String stringFromUtf8Lossy(byte[] bytes) {
        int end = Core.bytesLength(bytes);
        int bad = utf8ValidUntil(bytes, 0);
        if (bad == end) {
            return Core.fromValidUtf8(bytes, 0, end);
        }
        StringBuilder out = new StringBuilder();
        int at = 0;
        while (bad < end) {
            out.append(Core.fromValidUtf8(bytes, at, bad));
            out.append("�");
            at = bad - utf8SequenceLength(bytes, bad);
            bad = utf8ValidUntil(bytes, at);
        }
        out.append(Core.fromValidUtf8(bytes, at, end));
        return out.toString();
    }

    static String toHex(byte[] b) {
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

    static void keepInner(byte[] data) {
        kept = data;
    }

    public static void keep(byte[] data) {
        keepInner(data.clone());
    }

    static void keepMaybeInner(@Nullable byte[] data) {
        if (data != null) {
            kept = data;
        }
    }

    public static void keepMaybe(@Nullable byte[] data) {
        keepMaybeInner(data == null ? null : data.clone());
    }

    static byte[] heldInner() {
        return kept;
    }

    public static byte[] held() {
        return heldInner().clone();
    }

    static @Nullable byte[] heldIfInner(boolean present) {
        if (present) {
            return kept;
        } else {
            return null;
        }
    }

    public static @Nullable byte[] heldIf(boolean present) {
        @Nullable byte[] value = heldIfInner(present);
        return value == null ? null : value.clone();
    }

    public static String heldHex() {
        return toHex(kept);
    }

    public static byte[] same(byte[] data) {
        return data;
    }

    public static String decoded(byte[] data) {
        String strict;
        try {
            strict = Core.stringFromUtf8(data);
        } catch (RuntimeException ignored) {
            strict = "invalid";
        }
        return strict + " " + stringFromUtf8Lossy(data);
    }

    static void keepAllInner(List<byte[]> parts) {
        keptList = parts;
    }

    public static void keepAll(List<byte[]> parts) {
        keepAllInner(Core.listMapObjToObj(parts, element -> element.clone()));
    }

    public static String keptAllHex() {
        return Core.listJoinObj(keptList, ",", b -> toHex(b));
    }

    public static void feed(Sink sink) {
        sink.take(kept.clone());
    }

    static int counted(int one) {
        class NCell {
            int value;
        }
        final NCell n = new NCell();
        n.value = 0;
        IntSupplier next = () -> {
            n.value = n.value + 1;
            return n.value;
        };
        int t = n.value;
        int t2;
        try {
            t2 = Core.divIntInt(next.getAsInt(), one);
        } catch (RuntimeException ignored) {
            t2 = 0;
        }
        return t + t2;
    }

    static int thrown() {
        class NCell {
            int value;
        }
        final NCell n = new NCell();
        n.value = 0;
        IntSupplier next = () -> {
            n.value = n.value + 1;
            return n.value;
        };
        int t = n.value;
        int t2;
        try {
            t2 = next.getAsInt();
        } catch (RuntimeException ignored) {
            t2 = 0;
        }
        return t + t2;
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("bytes_host"));
        byte[] bytes = new byte[] { 1, 2 };
        kept = Core.bytesBuilderToBytes(Core.bytesBuilderConstructor());
        keptList = List.<byte[]>of();
        keepInner(bytes);
        Box box = new Box(heldInner());
        String t = heldHex() + " " + box.hex() + " ";
        @Nullable byte[] subject = heldIfInner(true);
        console.log(t + Core.bytesLength(subject == null ? box.getBytesInner() : subject));
        console.log(Integer.toString(counted(1)));
        console.log(Integer.toString(thrown()));
    }
}
