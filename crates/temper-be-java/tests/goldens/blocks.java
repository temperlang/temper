package blocks;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class BlocksGlobal {
    private BlocksGlobal() {}

    static final Console console;

    static int helper() {
        return 1;
    }

    static int shadowed() {
        int t = 0;
        {
            int helper2 = 5;
            t = t + helper2;
        }
        return t + helper();
    }

    static String redeclared() {
        String s = "";
        {
            int x = 1;
            s = s + (x + 1);
        }
        {
            String x = "a";
            s = s + x + "b";
        }
        return s;
    }

    static int scoped(int n) {
        int t = 0;
        {
            int doubled = n * 2;
            t = t + doubled;
        }
        int i = 0;
        while (i < n) {
            t = t + i;
            i = i + 1;
        }
        t = t + 1;
        return t;
    }

    static List<Integer> counts() {
        return List.<Integer>of(1, 2, 3);
    }

    static int held() {
        int t = 0;
        {
            List<Integer> list = counts();
            int length = list.size();
            int i = 0;
            while (i < length) {
                int c = Core.listGet(list, i);
                i = i + 1;
                t = t + c;
            }
        }
        List<Integer> b = new ArrayList<>();
        while (b.size() < 3) {
            t = t + 1;
            b.add(t);
        }
        {
            List<Integer> list = counts();
            int length = list.size();
            int i = 0;
            outer: while (i < length) {
                int c = Core.listGet(list, i);
                i = i + 1;
                List<Integer> list2 = counts();
                int length2 = list2.size();
                int i2 = 0;
                while (i2 < length2) {
                    int d = Core.listGet(list2, i2);
                    i2 = i2 + 1;
                    if (d > c) {
                        continue outer;
                    }
                    if (c == 3) {
                        break outer;
                    }
                    t = t + d;
                }
            }
        }
        return t;
    }

    static int chain(int n) {
        int d;
        if (n == 0) {
            d = 10;
        } else if (n == 1) {
            d = 11;
        } else {
            d = 12;
        }
        return d + n;
    }

    static int again(int n) {
        int d;
        if (n > 0) {
            d = n;
        } else {
            d = -n;
        }
        d = d + 1;
        return d;
    }

    static int partial(int n) {
        int total = 0;
        int d;
        if (n > 0) {
            d = n;
            total = total + d;
        } else {
            console.log("none");
        }
        return total;
    }

    static int unset(int n) {
        int d;
        if (n > 0) {
            d = n * 2;
        } else {
            console.log("unset");
        }
        return n;
    }

    static {
        console = Core.getConsole(Logger.getLogger("blocks"));
        console.log("shadowed " + shadowed());
        console.log("redeclared " + redeclared());
        console.log("scoped " + scoped(3));
        console.log("held " + held());
        console.log("chain " + chain(0) + " " + chain(1) + " " + chain(2));
        console.log("again " + again(2) + " " + again(-3));
        console.log("partial " + partial(2) + " " + partial(0));
        console.log("unset " + unset(3) + " " + unset(0));
    }
}
