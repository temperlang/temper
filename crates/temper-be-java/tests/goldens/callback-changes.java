package callback_changes;

import java.util.ArrayList;
import java.util.List;
import java.util.function.BiFunction;
import java.util.function.Function;
import java.util.function.IntBinaryOperator;
import java.util.function.IntFunction;
import java.util.function.IntPredicate;
import java.util.function.IntUnaryOperator;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class CallbackChangesGlobal {
    private CallbackChangesGlobal() {}

    static final List<Integer> f;
    static int peeks;
    static final List<Integer> g;
    static final List<String> w;
    static final List<String> v;
    static final List<Integer> h;
    static final List<Integer> j;
    static final List<Integer> k;
    static final List<Integer> r;
    static final List<Integer> t;
    static final List<Integer> u;
    static final List<Integer> s;

    static String show(List<Integer> ls) {
        return Core.listJoinInt(ls, ",", n -> Integer.toString(n));
    }

    static List<String> words() {
        List<String> w = new ArrayList<>();
        {
            int i = 0;
            while (i < 3) {
                w.add("w" + i);
                i = i + 1;
            }
        }
        return w;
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
        g = new ArrayList<>(List.<Integer>of(1, 2));
        IntBinaryOperator fn3 = (sum, n) -> {
            if (g.size() < 4) {
                g.add(9);
            }
            return sum * 10 + n;
        };
        int grown = Core.listedReduceIntToInt(g, 0, fn3);
        console.log("reduceFrom growing " + grown);
        w = words();
        Function<String, String> fn4 = s2 -> {
            if (w.size() > 1) {
                Core.listRemoveLast(w);
            }
            return s2;
        };
        List<String> shrunk = Core.listMapObjToObj(w, fn4);
        console.log("map shrinking " + Core.listJoinObj(shrunk, ",", s2 -> s2));
        v = words();
        BiFunction<String, String, String> fn6 = (acc, s2) -> {
            if (v.size() > 1) {
                Core.listRemoveLast(v);
            }
            return acc + s2;
        };
        String all = Core.listedReduceObj(v, fn6::apply);
        console.log("reduce shrinking " + all);
        h = new ArrayList<>(List.<Integer>of(1, 2));
        IntPredicate fn7 = n -> {
            if (h.size() < 4) {
                h.add(9);
            }
            return true;
        };
        List<Integer> filtered = Core.listFilterInt(h, fn7);
        console.log("filter growing " + show(filtered));
        j = new ArrayList<>(List.<Integer>of(1, 2));
        IntFunction<String> fn8 = n -> {
            if (j.size() < 4) {
                j.add(9);
            }
            return Integer.toString(n);
        };
        String joined = Core.listJoinInt(j, ",", fn8);
        console.log("join growing " + joined);
        k = new ArrayList<>(List.<Integer>of(1, 2, 3));
        IntUnaryOperator fn9 = n -> {
            if (n == 1) {
                Core.listSet(k, 1, 7);
            }
            return n;
        };
        List<Integer> seen = Core.listMapIntToInt(k, fn9);
        console.log("map setting " + show(seen));
        r = new ArrayList<>(List.<Integer>of(1, 2, 3, 4));
        IntBinaryOperator fn10 = (sum, n) -> {
            Core.listRemoveLast(r);
            return sum * 10 + n;
        };
        int fromIndex = Core.listedReduceIntToInt(Core.listFrom(r, 1), 0, fn10);
        console.log("reduceFromIndex shrinking " + fromIndex);
        t = new ArrayList<>(List.<Integer>of(3, 1, 2));
        IntBinaryOperator fn11 = (a, z) -> {
            Core.listSet(t, 0, 99);
            return a - z;
        };
        Core.listSortInt(t, fn11);
        u = new ArrayList<>(List.<Integer>of(3, 1, 2));
        IntBinaryOperator fn12 = (a, z) -> {
            int last = Core.listRemoveLast(u);
            u.add(last + 10);
            return a - z;
        };
        Core.listSortInt(u, fn12);
        console.log("same length " + show(t) + " " + show(u));
        s = new ArrayList<>(List.<Integer>of(3, 1, 2));
        IntBinaryOperator fn13 = (a, z) -> {
            if (s.size() < 40) {
                s.add(0);
            }
            return a - z;
        };
        Core.listSortInt(s, fn13);
        console.log("sorted " + s.size());
    }
}
