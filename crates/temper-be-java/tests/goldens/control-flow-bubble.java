package bubble;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.Objects;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class BubbleGlobal {
    private BubbleGlobal() {}

    static final Console console;

    static int more(@Nullable Integer x) {
        throw Core.bubble();
    }

    static String something(@Nullable String x) {
        if (x != null) {
            return x;
        } else {
            throw Core.bubble();
        }
    }

    static void report(@Nullable String x) {
        String message;
        try {
            message = something(x);
        } catch (RuntimeException ignored) {
            message = "null";
        }
        String suffix;
        try {
            int t;
            try {
                Objects.requireNonNull(x);
                t = 1;
            } catch (RuntimeException ignored2) {
                t = 0;
            }
            suffix = Integer.toString(more(t));
        } catch (RuntimeException ignored3) {
            suffix = "";
        }
        console.log(message + suffix);
    }

    static int calcRows(int cols, int total) {
        console.log("calcRows(" + cols + ", " + total + ")");
        if (Core.modIntInt(total, cols) != 0) {
            throw Core.bubble();
        }
        return Core.divIntInt(total, cols);
    }

    static int countBelow(String s) {
        int i = 0;
        while (i < Core.stringToInt(s)) {
            i = i + 1;
        }
        return i;
    }

    static int firstOver(int n) {
        int i = 0;
        while (i < 9) {
            i = i + 1;
            if (i > n) {
                break;
            }
        }
        return i;
    }

    static int sumSkipping(int n) {
        int sum = 0;
        {
            int i = 0;
            while (i < 5) {
                if (i == n) {
                    i = i + 1;
                    continue;
                }
                sum = sum + i;
                i = i + 1;
            }
        }
        return sum;
    }

    static int tenTimes(int n) {
        {
            int i = 0;
            while (i < 9) {
                if (i == n) {
                    return i * 10;
                }
                i = i + 1;
            }
        }
        throw Core.bubble();
    }

    static boolean isNone(@Nullable Integer r) {
        return r == null;
    }

    static String viaOrElse(int n) {
        int t;
        try {
            t = firstOver(n);
        } catch (RuntimeException ignored) {
            t = -1;
        }
        String t2 = t + " ";
        int t3;
        try {
            t3 = sumSkipping(n);
        } catch (RuntimeException ignored2) {
            t3 = -1;
        }
        String t4 = t2 + t3 + " ";
        int t5;
        try {
            t5 = tenTimes(n);
        } catch (RuntimeException ignored3) {
            t5 = -1;
        }
        return t4 + t5;
    }

    static int unreachableInt() {
        throw new AssertionError("panic");
    }

    static <T extends @Nullable Object> T failAs(T fallback) {
        throw Core.bubble();
    }

    static void bail() {
        throw Core.bubble();
    }

    static @Nullable String noName() {
        return null;
    }

    static void stop() {
        throw new AssertionError("panic");
    }

    static int half(int n) {
        if (n % 2 != 0) {
            bail();
            throw new AssertionError("panic");
        }
        if (n < 0) {
            return failAs(n);
        } else {
            return n / 2;
        }
    }

    static int pick(boolean b) {
        if (b) {
            return 1;
        } else {
            return unreachableInt();
        }
    }

    static @Nullable String named(boolean b) {
        if (b) {
            return "named";
        } else {
            return noName();
        }
    }

    static int chosen(boolean b) {
        int x;
        if (b) {
            x = 3;
            console.log("chosen");
        } else {
            unreachableInt();
            throw new AssertionError("panic");
        }
        return x;
    }

    static String shout(@Nullable String s) {
        if (s == null) {
            stop();
            throw new AssertionError("panic");
        }
        String t = s;
        return t + "!";
    }

    static int noisy(int n) {
        console.log("noisy " + n);
        if (n < 0) {
            throw Core.bubble();
        }
        return n;
    }

    static void dropAll() {
        try {
            noisy(1);
        } catch (RuntimeException ignored) {
        }
        try {
            noisy(-1);
        } catch (RuntimeException ignored2) {
        }
        noisy(2);
        noisy(3);
        try {
            noisy(-4);
        } catch (RuntimeException ignored3) {
            noisy(5);
        }
        noisy(-2);
        console.log("not reached");
    }

    static void dropGet(Map<String, Integer> m, String k) {
        Core.mappedGet(m, k);
        console.log("got " + k);
    }

    static void dropDiv(int x, int y) {
        Core.divIntInt(x, y);
        Core.modIntInt(x, y);
        console.log("divided by " + y);
    }

    static void dropInBlocks() {
        try {
            noisy(6);
            console.log("a");
            noisy(-6);
            console.log("b");
        } catch (RuntimeException ignored) {
            console.log("block bubbled");
        }
        try {
            noisy(7);
            console.log("doubled");
        } catch (RuntimeException ignored2) {
            console.log("not doubled");
        }
    }

    static void branch(int a, int b) {
        String c = a == 0 ? (b == 0 ? "00" : b == 1 ? "01" : b == 2 ? "02" : "0x") : a == 1 ? "1x" : a == 2 ? "2x" : a == 3 ? "3x" : "xx";
        console.log("branch(" + a + ", " + b + ") -> " + c);
    }

    static {
        console = Core.getConsole(Logger.getLogger("bubble"));
        report("hi");
        report(null);
        console.log(Integer.toString(calcRows(3, 6)));
        int t;
        try {
            t = countBelow("abc");
        } catch (RuntimeException ignored) {
            t = -1;
        }
        console.log(Integer.toString(t));
        int t2;
        try {
            t2 = firstOver(1);
        } catch (RuntimeException ignored2) {
            t2 = -1;
        }
        String t3 = t2 + " ";
        @Nullable Integer t4;
        try {
            t4 = firstOver(1);
        } catch (RuntimeException ignored3) {
            t4 = null;
        }
        console.log(t3 + isNone(t4));
        console.log(viaOrElse(2));
        console.log(viaOrElse(12));
        String t5 = pick(true) + " ";
        @Nullable String subject = named(true);
        String t6 = t5 + (subject == null ? "-" : subject) + " ";
        @Nullable String subject2 = named(false);
        console.log(t6 + (subject2 == null ? "null" : subject2));
        int t7;
        try {
            t7 = half(4);
        } catch (RuntimeException ignored4) {
            t7 = -1;
        }
        String t8 = t7 + " ";
        int t9;
        try {
            t9 = half(3);
        } catch (RuntimeException ignored5) {
            t9 = -1;
        }
        String t10 = t8 + t9 + " ";
        int t11;
        try {
            t11 = half(-2);
        } catch (RuntimeException ignored6) {
            t11 = -1;
        }
        console.log(t10 + t11);
        console.log(chosen(true) + " " + shout("hey"));
        Map<String, Integer> m = Core.mapConstructor(List.<Entry<String, Integer>>of(new SimpleImmutableEntry<String, Integer>("a", 1)));
        try {
            dropAll();
        } catch (RuntimeException ignored7) {
            console.log("dropAll bubbled");
        }
        try {
            dropGet(m, "a");
        } catch (RuntimeException ignored8) {
            console.log("get a bubbled");
        }
        try {
            dropGet(m, "b");
        } catch (RuntimeException ignored9) {
            console.log("get b bubbled");
        }
        try {
            dropDiv(6, 3);
        } catch (RuntimeException ignored10) {
            console.log("divide by 3 bubbled");
        }
        try {
            dropDiv(6, 0);
        } catch (RuntimeException ignored11) {
            console.log("divide by 0 bubbled");
        }
        dropInBlocks();
        branch(0, 2);
        branch(2, 0);
    }
}
