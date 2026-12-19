package error_params;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.function.BiFunction;
import java.util.function.Function;
import java.util.function.IntUnaryOperator;
import java.util.function.ToIntFunction;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;
import temper.std.regex.CodePart;
import temper.std.regex.CodePoints;
import temper.std.regex.CodeRange;
import temper.std.regex.CodeSet;
import temper.std.regex.Match;
import temper.std.regex.Regex;
import temper.std.regex.Repeat;
import temper.std.regex.Replacer;

public final class ErrorParamsGlobal {
    private ErrorParamsGlobal() {}

    static final Console console;
    static final List<String> ks;
    static final Map<String, Integer> m;

    static int find(String key) throws Missing {
        if (key.equals("one")) {
            return 1;
        }
        if (key.equals("two")) {
            return 2;
        }
        throw new Missing(key);
    }

    static <T extends @Nullable Object, R extends @Nullable Object> List<R> mapAll(List<T> xs, Function<T, R> f) {
        List<R> out = new ArrayList<>();
        {
            int length = xs.size();
            int i = 0;
            while (i < length) {
                T x = Core.listGet(xs, i);
                i = i + 1;
                out.add(f.apply(x));
            }
        }
        return Core.listCopyOf(out);
    }

    static List<Integer> found(List<String> keys) throws Missing {
        return mapAll(keys, k -> find(k));
    }

    static String shown(List<String> keys) {
        List<Integer> ns;
        @Nullable Missing caught = null;
        @Nullable List<Integer> held = null;
        try {
            held = found(keys);
        } catch (Missing failure) {
            caught = failure;
        }
        if (held == null) {
            Missing e = Core.requireNonNull(caught);
            return "missing " + e.key;
        } else {
            ns = held;
        }
        return Core.listJoinInt(ns, ",", n -> Integer.toString(n));
    }

    static int applied(IntUnaryOperator f, int n) throws Missing {
        return f.applyAsInt(n);
    }

    static int both(ToIntFunction<String> a, ToIntFunction<String> b, String key) {
        return a.applyAsInt(key) + b.applyAsInt(key);
    }

    static int word(String key) throws Unknown {
        if (key.equals("ten")) {
            return 10;
        }
        throw new Unknown(key);
    }

    static String either(String key) {
        int n;
        @Nullable ErrorParamsException caught = null;
        @Nullable Integer held = null;
        try {
            held = both(item -> find(item), item2 -> word(item2), key);
        } catch (ErrorParamsException failure) {
            caught = failure;
        }
        if (held == null) {
            ErrorParamsException e = Core.requireNonNull(caught);
            return e instanceof Missing ? "no " + ((Missing) e).key : e instanceof Unknown ? "unknown " + ((Unknown) e).word : Core.throwAssertionError("panic");
        } else {
            n = held;
        }
        return Integer.toString(n);
    }

    static String parts(List<String> keys) throws Missing {
        List<String> found = Core.listFilterObj(keys, k -> find(k) > 1);
        int total = Core.listedReduceObjToInt(keys, 0, (n, k2) -> n + find(k2));
        return Core.listJoinObj(found, ",", k3 -> k3) + " " + total + " " + Core.listJoinObj(keys, "+", k4 -> Integer.toString(find(k4)));
    }

    static String reduced() throws Missing {
        BiFunction<String, String, String> fn = (a, b) -> {
            if (find(b) > 0) {
                return a + b;
            } else {
                return a;
            }
        };
        return Core.listedReduceObj(ks, fn::apply);
    }

    static List<String> sortedByKey() throws Missing {
        return Core.listSorted(ks, (a, b) -> find(a) - find(b));
    }

    static void sortedHere() throws Missing {
        List<String> b = new ArrayList<>();
        Core.listAddAll(b, ks);
        Core.listSort(b, (x, y) -> find(y) - find(x));
    }

    static void each() throws Missing {
        {
            int length = ks.size();
            int i = 0;
            while (i < length) {
                String k = Core.listGet(ks, i);
                i = i + 1;
                console.log("each " + find(k));
            }
        }
    }

    static void codes() throws Missing {
        {
            String string = "ox";
            int i = 0;
            while (Core.stringHasIndex(string, i)) {
                int c = Core.stringGet(string, i);
                i = Core.stringNext(string, i);
                console.log("code " + find(c == 111 ? "one" : "six"));
            }
        }
    }

    static void entries() throws Missing {
        Core.mappedForEach(m, (k, v) -> console.log("entry " + k + " " + v));
        Core.mappedForEach(m, (k2, v2) -> console.log("entry " + find(k2) + " " + v2));
    }

    static List<Integer> listed() throws Missing {
        return Core.mappedToListWith(m, (k, v) -> find(k) + v);
    }

    static List<Integer> built() throws Missing {
        return new ArrayList<>(Core.mappedToListWith(m, (k, v) -> find(k) + v));
    }

    static Holder holding(String key) throws Missing {
        return new Holder(ErrorParamsGlobal::find, key);
    }

    static <T extends @Nullable Object> List<T> mapTwice(List<T> xs, Function<T, T> f) {
        List<T> once = mapAll(xs, f);
        return Core.listMapObjToObj(once, f);
    }

    static int upToTwo(int n) throws Missing {
        if (n > 2) {
            throw new Missing(Integer.toString(n));
        }
        return n + 1;
    }

    static int runSteps(List<Step> steps, int x) {
        int t = 0;
        {
            int length = steps.size();
            int i = 0;
            while (i < length) {
                Step s = Core.listGet(steps, i);
                i = i + 1;
                t = t + s.apply(x);
            }
        }
        return t;
    }

    static void addStep(List<Step> steps, Step f) {
        steps.add(f);
    }

    static int applyPlain(PlainStep f, int x) {
        return f.apply(x);
    }

    static int plusOne(int n) {
        return n + 1;
    }

    static String keyed(String text) throws Missing {
        Replacer fn = m -> {
            console.log("seen " + m.full.value);
            return Integer.toString(find(m.full.value));
        };
        return new Regex(new Repeat(new CodeSet(List.<CodePart>of(new CodeRange(97, 122)), false), 1, null, false)).replace(text, fn);
    }

    static String bracketed(Match m) {
        return "<" + m.full.value + ">";
    }

    static {
        console = Core.getConsole(Logger.getLogger("error_params"));
        List<Integer> doubled = mapAll(List.<Integer>of(1, 2, 3), n -> n * 2);
        IntUnaryOperator safe = n -> n + 1;
        console.log(Core.listJoinInt(doubled, ",", n -> Integer.toString(n)) + " " + safe.applyAsInt(1));
        List<Integer> named;
        try {
            named = mapAll(List.<String>of("two", "one"), ErrorParamsGlobal::find);
        } catch (Missing ignored) {
            named = List.<Integer>of();
        }
        console.log(shown(List.<String>of("one", "two")) + " " + shown(List.<String>of("one", "six", "ten")) + " " + named.size());
        int six;
        try {
            six = applied(n -> n * 3, 2);
        } catch (Missing ignored2) {
            six = -1;
        }
        console.log(Integer.toString(six));
        int twelve;
        try {
            twelve = both(ErrorParamsGlobal::find, k -> 10, "two");
        } catch (Missing ignored3) {
            twelve = -1;
        }
        int lost;
        try {
            lost = both(ErrorParamsGlobal::find, ErrorParamsGlobal::find, "six");
        } catch (Missing e) {
            console.log("lost " + e.key);
            lost = -1;
        }
        console.log(twelve + " " + lost);
        console.log(either("one") + " " + either("ten"));
        String t;
        try {
            t = parts(List.<String>of("one", "two"));
        } catch (Missing ignored4) {
            t = "?";
        }
        console.log(t);
        String t2;
        try {
            t2 = parts(List.<String>of("one", "six"));
        } catch (Missing e2) {
            t2 = "missing " + e2.key;
        }
        console.log(t2);
        console.log(Core.listJoinInt(Core.listSortedInt(List.<Integer>of(3, 1, 2), (a, b) -> a - b), ",", n -> Integer.toString(n)));
        ks = List.<String>of("one", "two", "six");
        m = Core.mapConstructor(List.<Entry<String, Integer>>of(new SimpleImmutableEntry<String, Integer>("one", 1), new SimpleImmutableEntry<String, Integer>("six", 2)));
        List<Integer> safeBuilt = new ArrayList<>(Core.mappedToListWith(m, (k, v) -> v * 10));
        safeBuilt.add(30);
        String t3;
        try {
            t3 = reduced();
        } catch (Missing ignored5) {
            t3 = "r";
        }
        String t4 = t3 + " ";
        int t5;
        try {
            t5 = sortedByKey().size();
        } catch (Missing ignored6) {
            t5 = -1;
        }
        console.log(t4 + t5);
        try {
            sortedHere();
        } catch (Missing ignored7) {
            console.log("sort failed");
        }
        try {
            each();
        } catch (Missing ignored8) {
            console.log("each failed");
        }
        try {
            codes();
        } catch (Missing ignored9) {
            console.log("codes failed");
        }
        try {
            entries();
        } catch (Missing ignored10) {
            console.log("entries failed");
        }
        int t6;
        try {
            t6 = listed().size();
        } catch (Missing ignored11) {
            t6 = -2;
        }
        String t7 = t6 + " ";
        int t8;
        try {
            t8 = built().size();
        } catch (Missing ignored12) {
            t8 = -3;
        }
        console.log(t7 + t8 + " " + Core.listJoinInt(safeBuilt, ",", n -> Integer.toString(n)));
        Holder held = new Holder(k -> 4, "four");
        @Nullable Holder heldTwo;
        try {
            heldTwo = holding("two");
        } catch (Missing ignored13) {
            heldTwo = null;
        }
        @Nullable Holder heldSix;
        try {
            heldSix = holding("six");
        } catch (Missing e3) {
            console.log("missing " + e3.key);
            heldSix = null;
        }
        String t9 = held.n + " ";
        @Nullable Integer subject = heldTwo == null ? null : Integer.valueOf(heldTwo.n);
        String t10 = t9 + (subject == null ? -1 : subject) + " ";
        @Nullable Integer subject2 = heldSix == null ? null : Integer.valueOf(heldSix.n);
        console.log(t10 + (subject2 == null ? -1 : subject2));
        List<Integer> bumped = Core.listMapIntToInt(List.<Integer>of(1, 2), safe);
        List<Integer> twice = mapTwice(List.<Integer>of(1, 2), safe::applyAsInt);
        List<Integer> failed;
        try {
            failed = mapTwice(List.<Integer>of(1, 2), ErrorParamsGlobal::upToTwo);
        } catch (Missing e4) {
            console.log("missing " + e4.key);
            failed = List.<Integer>of();
        }
        console.log(Core.listJoinInt(bumped, ",", n -> Integer.toString(n)) + " " + Core.listJoinInt(twice, ",", n -> Integer.toString(n)) + " " + failed.size());
        List<Step> stepList = List.<Step>of(ErrorParamsGlobal::plusOne, n -> n * 2);
        List<Step> stepBuilder = new ArrayList<>();
        stepBuilder.add(ErrorParamsGlobal::plusOne);
        addStep(stepBuilder, n -> n * 10);
        console.log("steps " + runSteps(stepList, 3) + " " + runSteps(List.copyOf(stepBuilder), 1) + " " + stepBuilder.size());
        List<Step> failingSteps = new ArrayList<>();
        addStep(failingSteps, n -> find("three") + n);
        int stepsFailed;
        try {
            stepsFailed = runSteps(List.copyOf(failingSteps), 0);
        } catch (Missing e5) {
            console.log("missing " + e5.key);
            stepsFailed = -1;
        }
        PlainStep firstPlain = Core.listGet(stepBuilder, 0)::apply;
        Step backToStep = firstPlain::apply;
        IntUnaryOperator asMapper = firstPlain::apply;
        List<Integer> mappedOnce = Core.listMapIntToInt(List.<Integer>of(1, 2), firstPlain::apply);
        List<Integer> mappedKept = Core.listMapIntToInt(List.<Integer>of(3), asMapper);
        PlainStep mapperPlain = asMapper::applyAsInt;
        console.log("converted " + firstPlain.apply(1) + " " + applyPlain(firstPlain, 2) + " " + backToStep.apply(3) + " " + runSteps(List.<Step>of(backToStep, firstPlain::apply), 0) + " " + stepsFailed);
        console.log("mapped " + Core.listJoinInt(mappedOnce, ",", n -> Integer.toString(n)) + " " + Core.listGet(mappedKept, 0) + " " + applyPlain(mapperPlain, 5));
        String allKeyed;
        try {
            allKeyed = keyed("one+two");
        } catch (Missing ignored14) {
            allKeyed = "?";
        }
        String noneKeyed;
        try {
            noneKeyed = keyed("one+six+ten");
        } catch (Missing e6) {
            noneKeyed = "missing " + e6.key;
        }
        String plain = new Regex(new CodePoints("o")).replace("two", m2 -> "0");
        console.log(allKeyed + " " + noneKeyed + " " + plain + " " + new Regex(new CodePoints("w")).replace("two", ErrorParamsGlobal::bracketed));
    }
}
