package nullables;

import java.util.Objects;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class NullablesGlobal {
    private NullablesGlobal() {}

    static final Console console;

    public static String describe(@Nullable Integer x) {
        if (x == null) {
            return "none";
        }
        return "some " + (x + 1);
    }

    public static @Nullable String firstWord(@Nullable String s) {
        if (s != null && !s.equals("")) {
            return s;
        } else {
            return null;
        }
    }

    static boolean same(@Nullable String a, @Nullable String b) {
        return Objects.equals(a, b);
    }

    static boolean sameInt(@Nullable Integer a, @Nullable Integer b) {
        return Objects.equals(a, b);
    }

    static int parse(String s) {
        {
            @Nullable Integer subject = Core.stringToInt(s);
            if (subject == null) {
                return -1;
            } else {
                return subject;
            }
        }
    }

    static int halved(String s, int d) {
        int t;
        @Nullable Integer subject = Core.stringToInt(s);
        if (subject == null) {
            return -1;
        } else {
            t = subject;
        }
        return t / d;
    }

    static @Nullable Integer positive(int n) {
        if (n < 0) {
            return null;
        }
        return n;
    }

    static int checked(int n) {
        {
            @Nullable Integer subject = positive(n);
            if (subject == null) {
                throw new AssertionError("panic");
            } else {
                return subject;
            }
        }
    }

    public static int stops() {
        throw new AssertionError("panic");
    }

    static int orZero(@Nullable Integer x) {
        if (x == null) {
            return 0;
        } else {
            return x;
        }
    }

    static String reason(int n, @Nullable String why) {
        if (positive(n) != null) {
            return "ok";
        } else if (why == null) {
            return "fails";
        } else {
            return why;
        }
    }

    static void varying() {
        @Nullable Integer maybe = null;
        console.log(Boolean.toString(maybe == null));
        maybe = 3;
        console.log(Boolean.toString(maybe != null));
    }

    static {
        console = Core.getConsole(Logger.getLogger("nullables"));
        console.log(describe(null));
        console.log(describe(41));
        @Nullable String subject = firstWord("hi");
        console.log(subject == null ? "nothing" : subject);
        @Nullable String subject2 = firstWord("");
        console.log(subject2 == null ? "nothing" : subject2);
        console.log(same(null, null) + " " + same("a", null) + " " + same(null, "a") + " " + same("a", "a"));
        console.log(sameInt(1, 2) + " " + sameInt(3, 3) + " " + sameInt(null, 3));
        console.log(parse("12") + " " + parse("x"));
        console.log(halved("12", 2) + " " + halved("x", 2));
        console.log(Integer.toString(checked(7)));
        console.log(orZero(null) + " " + orZero(5));
        varying();
        Node list = new Node(1, new Node(2, new Node(3, null)));
        console.log(Integer.toString(list.last()));
        @Nullable Node tail = list.next;
        if (tail != null) {
            console.log(Integer.toString(tail.value));
        }
        if (positive(-1) == null) {
            console.log("negative");
        }
        @Nullable Integer subject3 = positive(-2);
        int fallback = subject3 == null ? 0 : subject3;
        console.log(Integer.toString(fallback));
        console.log(reason(1, null) + " " + reason(-1, null) + " " + reason(-1, "bad"));
    }
}
