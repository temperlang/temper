package errors;

import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;
import temper.core.ParseError;

public final class ErrorsGlobal {
    private ErrorsGlobal() {}

    static final Console console;

    static int more(@Nullable Integer x) throws Missing {
        throw new Missing();
    }

    static String something(@Nullable String x) throws Missing {
        if (x != null) {
            return x;
        } else {
            throw new Missing();
        }
    }

    static void report(@Nullable String x) {
        String message;
        try {
            message = something(x);
        } catch (Missing ignored) {
            message = "null";
        }
        String suffix;
        try {
            suffix = Integer.toString(more(x != null ? 1 : 0));
        } catch (Missing ignored2) {
            suffix = "";
        }
        console.log(message + suffix);
    }

    static int calcRows(int cols, int total) throws Missing {
        console.log("calcRows(" + cols + ", " + total + ")");
        if (Core.mod(total, cols) != 0) {
            throw new Missing();
        }
        return Core.div(total, cols);
    }

    static int parsed(String s) throws ParseError {
        return Core.stringToInt(s);
    }

    static int countBelow(String s) throws ParseError {
        int i = 0;
        while (i < parsed(s)) {
            i = i + 1;
        }
        return i;
    }

    static int firstOver(int n) throws Missing {
        int i = 0;
        while (i < 9) {
            i = i + 1;
            if (i > n) {
                break;
            }
        }
        return i;
    }

    static int sumSkipping(int n) throws Missing {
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

    static int tenTimes(int n) throws Missing {
        {
            int i = 0;
            while (i < 9) {
                if (i == n) {
                    return i * 10;
                }
                i = i + 1;
            }
        }
        throw new Missing();
    }

    static boolean isNone(@Nullable Integer r) {
        return r == null;
    }

    static String viaOrElse(int n) {
        int t;
        try {
            t = firstOver(n);
        } catch (Missing ignored) {
            t = -1;
        }
        String t2 = t + " ";
        int t3;
        try {
            t3 = sumSkipping(n);
        } catch (Missing ignored2) {
            t3 = -1;
        }
        String t4 = t2 + t3 + " ";
        int t5;
        try {
            t5 = tenTimes(n);
        } catch (Missing ignored3) {
            t5 = -1;
        }
        return t4 + t5;
    }

    static int logged(String s) throws ParseError {
        console.log("parse " + s);
        return Core.stringToInt(s);
    }

    static int noted(int n) {
        console.log("note " + n);
        return n;
    }

    static int unreachableInt() {
        throw new AssertionError("panic");
    }

    static <T extends @Nullable Object> T failAs(T fallback) throws Missing {
        throw new Missing();
    }

    static void bail() throws Missing {
        throw new Missing();
    }

    static @Nullable String noName() {
        return null;
    }

    static void stop() {
        throw new AssertionError("panic");
    }

    static int half(int n) throws Missing {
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

    static void branch(int a, int b) {
        String c = a == 0 ? (b == 0 ? "00" : b == 1 ? "01" : b == 2 ? "02" : "0x") : a == 1 ? "1x" : a == 2 ? "2x" : a == 3 ? "3x" : "xx";
        console.log("branch(" + a + ", " + b + ") -> " + c);
    }

    static {
        console = Core.getConsole(Logger.getLogger("errors"));
        report("hi");
        report(null);
        console.log(Integer.toString(calcRows(3, 6)));
        int t;
        try {
            t = countBelow("abc");
        } catch (ParseError ignored) {
            t = -1;
        }
        console.log(Integer.toString(t));
        int t2;
        try {
            t2 = firstOver(1);
        } catch (Missing ignored2) {
            t2 = -1;
        }
        String t3 = t2 + " ";
        @Nullable Integer t4;
        try {
            t4 = firstOver(1);
        } catch (Missing ignored3) {
            t4 = null;
        }
        console.log(t3 + isNone(t4));
        console.log(viaOrElse(2));
        console.log(viaOrElse(12));
        int t5;
        try {
            t5 = logged("1");
        } catch (ParseError ignored4) {
            t5 = 0;
        }
        String t6 = noted(t5) + " ";
        int t7;
        try {
            t7 = logged("x");
        } catch (ParseError ignored5) {
            t7 = 2;
        }
        console.log(t6 + t7);
        String t8 = pick(true) + " ";
        @Nullable String subject = named(true);
        String t9 = t8 + (subject == null ? "-" : subject) + " ";
        @Nullable String subject2 = named(false);
        console.log(t9 + (subject2 == null ? "null" : subject2));
        int t10;
        try {
            t10 = half(4);
        } catch (Missing ignored6) {
            t10 = -1;
        }
        String t11 = t10 + " ";
        int t12;
        try {
            t12 = half(3);
        } catch (Missing ignored7) {
            t12 = -1;
        }
        String t13 = t11 + t12 + " ";
        int t14;
        try {
            t14 = half(-2);
        } catch (Missing ignored8) {
            t14 = -1;
        }
        console.log(t13 + t14);
        console.log(chosen(true) + " " + shout("hey"));
        branch(0, 2);
        branch(2, 0);
    }
}
