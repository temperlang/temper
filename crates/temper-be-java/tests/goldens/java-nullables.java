package java_nullables;

import java.util.Objects;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class JavaNullablesGlobal {
    private JavaNullablesGlobal() {}

    static final Console console;
    static volatile int calls;

    static boolean same(@Nullable Integer a, @Nullable Integer b) {
        if (a != null && b != null) {
            return a.intValue() == b;
        } else {
            return false;
        }
    }

    static boolean sameFlag(@Nullable Boolean a, @Nullable Boolean b) {
        if (a != null && b != null) {
            return a.booleanValue() == b;
        } else {
            return false;
        }
    }

    static boolean sameLong(@Nullable Long a, @Nullable Long b) {
        return Objects.equals(a, b);
    }

    static int noted(int n) {
        synchronized (JavaNullablesGlobal.class) {
            calls = calls + 1;
        }
        console.log("noted " + n + " at " + calls);
        return n;
    }

    static @Nullable Integer half(int n) {
        if (n % 2 != 0) {
            return null;
        }
        return n / 2;
    }

    static @Nullable Integer pick(boolean c, @Nullable Integer x) {
        if (c) {
            return x;
        } else {
            return 7;
        }
    }

    static @Nullable Integer below(int i) {
        if (i < 3) {
            return i;
        } else {
            return null;
        }
    }

    static int count(int limit) {
        int i = 0;
        while (true) {
            @Nullable Integer subject = below(i);
            if ((subject == null ? limit : subject) >= limit) {
                break;
            }
            i = i + 1;
        }
        return i;
    }

    static {
        console = Core.getConsole(Logger.getLogger("java_nullables"));
        calls = 0;
        console.log(same(1000, 1000) + " " + same(1000, 1001) + " " + same(null, 1));
        console.log(sameFlag(true, true) + " " + sameLong(5000000000L, 5000000000L));
        int t = noted(1);
        @Nullable Integer subject = half(noted(3));
        console.log(Integer.toString(t + (subject == null ? noted(4) : subject)));
        boolean t2 = noted(2) > 0;
        if (t2) {
            @Nullable Integer subject2 = half(5);
            t2 = (subject2 == null ? 0 : subject2) == 0;
        }
        console.log(Boolean.toString(t2));
        int t3;
        if (calls > 3) {
            @Nullable Integer subject3 = half(8);
            t3 = subject3 == null ? 1 : subject3;
        } else {
            t3 = 2;
        }
        console.log(Integer.toString(t3));
        @Nullable Integer subject4 = pick(false, null);
        String t4 = (subject4 == null ? -1 : subject4) + " ";
        @Nullable Integer subject5 = pick(true, null);
        console.log(t4 + (subject5 == null ? -1 : subject5));
        console.log(Integer.toString(count(9)));
    }
}
