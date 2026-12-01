package callback_changes;

import java.util.ArrayList;
import java.util.List;
import java.util.function.IntBinaryOperator;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class CallbackChangesGlobal {
    private CallbackChangesGlobal() {}

    static final List<Integer> f;
    static int peeks;
    static final List<Integer> t;
    static final List<Integer> u;
    static final List<Integer> s;

    static String show(List<Integer> ls) {
        return Core.listJoinInt(ls, ",", n -> Integer.toString(n));
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("callback_changes"));
        List<Integer> b = new ArrayList<>(List.<Integer>of(1, 2));
        Core.listAddAll(b, b);
        List<Integer> c = new ArrayList<>(List.<Integer>of(1, 2));
        Core.listAddAll(c, c, 1);
        List<Integer> d = new ArrayList<>(List.<Integer>of(1, 2, 3));
        List<Integer> removed = Core.listSplice(d, 1, 1, d);
        console.log("self " + show(b) + " " + show(c) + " " + show(d) + " " + show(removed));
        List<Integer> e = new ArrayList<>(List.<Integer>of(1, 2));
        List<Integer> kept = Core.listFilterInt(e, n -> n > 0);
        e.add(3);
        console.log("filter " + show(kept) + " " + show(e));
        f = new ArrayList<>(List.<Integer>of(3, 1, 2));
        peeks = 0;
        IntBinaryOperator fn2 = (a, z) -> {
            peeks = peeks + f.size();
            return a - z;
        };
        Core.listSortInt(f, fn2);
        console.log("peeking " + show(f));
        t = new ArrayList<>(List.<Integer>of(3, 1, 2));
        IntBinaryOperator fn3 = (a, z) -> {
            Core.listSet(t, 0, 99);
            return a - z;
        };
        Core.listSortInt(t, fn3);
        u = new ArrayList<>(List.<Integer>of(3, 1, 2));
        IntBinaryOperator fn4 = (a, z) -> {
            int last = Core.listRemoveLast(u);
            u.add(last + 10);
            return a - z;
        };
        Core.listSortInt(u, fn4);
        console.log("same length " + show(t) + " " + show(u));
        s = new ArrayList<>(List.<Integer>of(3, 1, 2));
        IntBinaryOperator fn5 = (a, z) -> {
            if (s.size() < 40) {
                s.add(0);
            }
            return a - z;
        };
        Core.listSortInt(s, fn5);
        console.log("sorted " + s.size());
    }
}
