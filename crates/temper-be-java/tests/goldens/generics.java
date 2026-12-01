package generics;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.MissingKey;
import temper.core.Nullable;

public final class GenericsGlobal {
    private GenericsGlobal() {}

    static final Console console;
    static final Map<String, Integer> tally;

    static <S, T> T tagged(T x) {
        return x;
    }

    static <T> int countOf(int n) {
        List<T> b = new ArrayList<>();
        return b.size() + n;
    }

    static <S extends Scene, T> T relayed(T x) {
        return tagged(x);
    }

    static boolean noneIn(int length) {
        return length == 0;
    }

    public static <T> T first(List<T> items, T fallback) {
        if (noneIn(items.size())) {
            return fallback;
        } else {
            return Core.listGet(items, 0);
        }
    }

    static <T> T held(Holder<T> h) {
        return h.getHeld();
    }

    static int total(List<Integer> ns) {
        int sum = 0;
        {
            int i = 0;
            while (i < ns.size()) {
                sum = sum + Core.listGet(ns, i);
                i = i + 1;
            }
        }
        return sum;
    }

    static void indexed() {
        List<Integer> counts = new ArrayList<>();
        counts.add(1);
        counts.add(10);
        int at = 0;
        {
            int k = at;
            Core.listSet(counts, k, Core.listGet(counts, k) + 4);
        }
        Core.listSet(counts, 1, Core.listGet(counts, 1) * 3);
        int t = at;
        at = t + 1;
        int k2 = t;
        int t2 = Core.listGet(counts, k2);
        Core.listSet(counts, k2, t2 + 1);
        int was = t2;
        int k3 = at;
        int t3 = Core.listGet(counts, k3) + 1;
        Core.listSet(counts, k3, t3);
        int pre = t3;
        int t4 = Core.listGet(counts, 0);
        Core.listSet(counts, 0, t4 - 1);
        int post = t4;
        int t5 = Core.listGet(counts, 0) - 1;
        Core.listSet(counts, 0, t5);
        int down = t5;
        console.log(was + " " + pre + " " + post + " " + down + " " + at);
    }

    static void both() {
        int x = 1;
        int y = 10;
        int t = x;
        x = t + 1;
        int t9 = t;
        int t2 = y;
        y = t2 + 1;
        int locals = t9 + t2;
        Counter p = new Counter(100);
        Counter q = new Counter(1000);
        int t3 = p.n;
        p.n = t3 + 1;
        int t10 = t3;
        int t4 = q.n;
        q.n = t4 + 1;
        int fields = t10 + t4;
        int t5 = p.n;
        p.n = t5 + 1;
        int t11 = t5;
        int t6 = p.n;
        p.n = t6 + 1;
        int same = t11 + t6;
        List<Integer> a = new ArrayList<>();
        a.add(3);
        List<Integer> b = new ArrayList<>();
        b.add(30);
        int i = 0;
        int k = i;
        int t7 = Core.listGet(a, k);
        Core.listSet(a, k, t7 + 1);
        int t12 = t7;
        int k2 = i;
        int t8 = Core.listGet(b, k2);
        Core.listSet(b, k2, t8 + 1);
        int items = t12 + t8;
        console.log(locals + " " + x + " " + y + " " + fields + " " + same + " " + p.n + " " + q.n + " " + items + " " + Core.listGet(a, 0) + " " + Core.listGet(b, 0));
    }

    static int bump(String key) throws MissingKey {
        tally.put(key, Core.mappedGet(tally, key) - 1);
        int t = Core.mappedGet(tally, key);
        tally.put(key, t + 1);
        int before = t;
        int t2 = Core.mappedGet(tally, key) + 1;
        tally.put(key, t2);
        int after = t2;
        return before + after;
    }

    static boolean firstSame(List<Integer> a, List<Integer> b) {
        return Core.listGet(a, 0).intValue() == Core.listGet(b, 0);
    }

    static {
        console = Core.getConsole(Logger.getLogger("generics"));
        List<Integer> ns = List.<Integer>of(1, 2, 3);
        List<Integer> none = List.<Integer>of();
        console.log(total(ns) + " " + first(ns, 0) + " " + first(none, -1));
        console.log(first(List.<String>of("a", "b"), "z"));
        Box<String> box = new Box<String>("boxed");
        console.log(held(box));
        Entry<String, Integer> pair = box.pairWith(7);
        console.log(pair.getKey() + " " + pair.getValue());
        Shelf<Named> shelf = new Shelf<Named>(List.<Named>of(new Named("ann"), new Named("bo")));
        @Nullable String subject = shelf.firstName();
        console.log(subject == null ? "none" : subject);
        List<Named> noNames = List.<Named>of();
        Shelf<Named> empty = new Shelf<Named>(noNames);
        @Nullable String subject2 = empty.firstName();
        console.log(subject2 == null ? "none" : subject2);
        int n = shelf.tally(1) + shelf.tally(2);
        console.log(tagged(4) + " " + tagged("t") + " " + countOf(3) + " " + relayed(5) + " " + n);
        List<String> builder = new ArrayList<>();
        builder.add("x");
        builder.add("y");
        Core.listAdd(builder, "w", 0);
        console.log(builder.size() + " " + Core.listGet(builder, 0) + " " + Core.listRemoveLast(builder));
        List<String> built = List.copyOf(builder);
        console.log(built.size() + " " + Core.listGetOr(built, 5, "?") + " " + Core.listGet(Core.listSlice(built, 1, 2), 0));
        Map<String, Integer> m = Core.mapConstructor(List.<Entry<String, Integer>>of(new SimpleImmutableEntry<String, Integer>("a", 1), new SimpleImmutableEntry<String, Integer>("b", 2)));
        int t;
        try {
            t = Core.mappedGet(m, "b");
        } catch (MissingKey ignored) {
            t = -1;
        }
        String t2 = t + " ";
        int t3;
        try {
            t3 = Core.mappedGet(m, "c");
        } catch (MissingKey ignored2) {
            t3 = -1;
        }
        console.log(t2 + t3 + " " + m.containsKey("a") + " " + m.size());
        Map<String, @Nullable Integer> mb = new LinkedHashMap<>();
        mb.put("q", 5);
        mb.put("n", null);
        @Nullable Integer subject3 = mb.getOrDefault("q", 0);
        String t4 = (subject3 == null ? -2 : subject3) + " ";
        @Nullable Integer subject4 = mb.getOrDefault("n", 0);
        console.log(t4 + (subject4 == null ? -2 : subject4) + " " + mb.containsKey("n"));
        @Nullable Integer subject6 = Core.mapBuilderRemove(mb, "q");
        @Nullable String subject5 = subject6 == null ? null : Integer.toString(subject6);
        console.log(subject5 == null ? "null" : subject5);
        @Nullable Integer subject7 = mb.getOrDefault("z", null);
        String t5 = (subject7 == null ? -3 : subject7) + " ";
        @Nullable String subject8 = Core.listGetOr(built, 7, null);
        console.log(t5 + (subject8 == null ? "none" : subject8));
        console.log(Integer.toString(List.copyOf(mb.keySet()).size()));
        indexed();
        both();
        tally = new LinkedHashMap<>();
        tally.put("k", 2);
        int t6;
        try {
            t6 = bump("k");
        } catch (MissingKey ignored3) {
            t6 = -1;
        }
        String t7 = t6 + " ";
        int t8;
        try {
            t8 = bump("z");
        } catch (MissingKey ignored4) {
            t8 = -1;
        }
        String t9 = t7 + t8 + " ";
        int t10;
        try {
            t10 = Core.mappedGet(tally, "k");
        } catch (MissingKey ignored5) {
            t10 = -1;
        }
        console.log(t9 + t10);
        console.log(firstSame(List.<Integer>of(1000), List.<Integer>of(1000)) + " " + firstSame(List.<Integer>of(1000), List.<Integer>of(7)));
    }
}
