package flat_options;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.Optional;
import java.util.function.BiFunction;
import java.util.function.Function;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.LateInit;
import temper.core.Nullable;

public final class FlatOptionsGlobal {
    private FlatOptionsGlobal() {}

    static final Console console;

    static <U> @Nullable U firstOrNull(List<U> ls) {
        if (ls.isEmpty()) {
            return null;
        } else {
            return Core.listGet(ls, 0);
        }
    }

    static <U extends Named> String notNull(U u) {
        return true + " " + false;
    }

    static <U extends Named> String nameOr(U u, U fallback) {
        return u.name;
    }

    static <U extends Named> @Nullable String nameOf(U u) {
        return u.name;
    }

    static <U extends Named> String nameOrElse(U u, String fallback) {
        String subject = u.name;
        return subject == null ? fallback : subject;
    }

    static <U extends Named> String branched(U u) {
        String s = u.name;
        s = s + ".";
        s = s + "!";
        while (true) {
            return s + "~";
        }
    }

    static <U> String checked(U u, U o) {
        return true + " " + false + " " + false;
    }

    static <U extends Named> String heldName(U u) {
        String name = u.name;
        @Nullable Boolean empty = name == null ? null : Boolean.valueOf(name.isEmpty());
        return (name != null) + " " + (empty == null || empty) + " " + u.name;
    }

    static <U extends Named> String keptName(U u, String fallback) {
        @Nullable String declared = u.name;
        @Nullable String changing = u.name;
        if (fallback.equals("x")) {
            changing = null;
        }
        String first = declared == null ? fallback : declared;
        String t = first + " ";
        @Nullable String part = changing == null ? fallback : changing;
        return t + (part == null ? "null" : part);
    }

    static String guarded(String s) {
        if (s == null) {
            return "was null";
        } else {
            return s;
        }
    }

    static int sumOr(int i, int j) {
        return i;
    }

    static int counted() {
        console.log("counted");
        return 1;
    }

    static boolean isCounted() {
        counted();
        return true;
    }

    static boolean yes() {
        console.log("yes");
        return true;
    }

    static boolean no() {
        console.log("no");
        return false;
    }

    static boolean orCounted() {
        if (yes()) {
            return true;
        } else {
            counted();
            return true;
        }
    }

    static boolean andCounted() {
        if (no()) {
            counted();
            return false;
        } else {
            return false;
        }
    }

    static int countedPast(int n) {
        int i = 0;
        while (true) {
            counted();
            i = i + 1;
            if (i > n) {
                return i * 2;
            }
        }
    }

    static String indexed(String s, int si) {
        int sio = si;
        return false + " " + true + " " + Core.stringCountBetween(s, si, s.length());
    }

    static String reads(Named n, int i, long l, double f, boolean b) {
        return (n.name == null) + " " + false + " " + true + " " + false + " " + true + " " + false + " " + true + " " + false;
    }

    static int looped(int i, double f) {
        int n = 0;
        n = n + 2;
        counted();
        counted();
        return n;
    }

    static <V> @Nullable V eitherOr(@Nullable V a, @Nullable V b) {
        if (a != null) {
            return a;
        } else {
            return b;
        }
    }

    static <V> boolean isNull(@Nullable V x) {
        return x == null;
    }

    static <V> @Nullable V orElse(@Nullable V x, @Nullable V y) {
        if (x == null) {
            return y;
        } else {
            return x;
        }
    }

    static <U, T extends U> U firstNonNull(List<@Nullable T> ls) {
        {
            int length = ls.size();
            int i = 0;
            while (i < length) {
                @Nullable T el = Core.listGet(ls, i);
                i = i + 1;
                if (el != null) {
                    return el;
                }
            }
        }
        throw new AssertionError("panic");
    }

    static <V extends Titled & Sized> String describe(@Nullable V v) {
        if (v != null) {
            return v.title() + ": " + v.size();
        } else {
            return "none";
        }
    }

    static <W extends Titled, V extends W> String describeBoth(@Nullable V v) {
        if (v != null) {
            return v.title() + " " + ((Sized) v).size();
        } else {
            return "none";
        }
    }

    static <A extends Titled & Sized, B extends A> String throughA(B b) {
        return b.title() + " " + b.size();
    }

    static <W extends Titled, V extends W> String after(@Nullable V v) {
        if (v != null) {
            return ((Sized) v).size() + " " + v.title();
        } else {
            return "none";
        }
    }

    static <U extends Sized & Labeled> String label(U u) {
        return u.toString();
    }

    static <U extends Sized & Labeled, W extends U> String labelVia(W w) {
        return w.toString();
    }

    static <V extends Sized & Labeled> String maybeLabel(@Nullable V v) {
        return v == null ? "null" : v.toString();
    }

    static <T extends @Nullable Object, W extends T, X extends W> List<T> chain(T t, W w, X x) {
        return Core.<T>listOf(t, w, x);
    }

    static <X extends W, W extends T, T extends @Nullable Object> List<T> forward(X x, W w, T t) {
        return Core.<T>listOf(t, w, x);
    }

    static <S extends @Nullable Object, T extends @Nullable Object, W extends S> int sides(S s, T t, W w) {
        List<S> ss = Core.<S>listOf(s, w);
        List<T> ts = Core.<T>listOf(t, Core.<W, T>uncheckedCast(w));
        return ss.size() + ts.size();
    }

    static String orNull(@Nullable String w) {
        if (w == null) {
            return "null";
        } else {
            return w;
        }
    }

    static <T extends @Nullable Object> Generator<T> generated(Supplier<Generator<T>> make) {
        return make.get();
    }

    static Generator<@Nullable String> maybeWords() {
        Supplier<Generator<@Nullable String>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class WordsCell {
                @LateInit List<@Nullable String> value;
            }
            final WordsCell words = new WordsCell();
            class ICell {
                int value;
            }
            final ICell i = new ICell();
            i.value = 0;
            Function<Generator<@Nullable String>, Result<@Nullable String>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            words.value = Core.<@Nullable String>listOf(null, "a");
                            i.value = 0;
                            caseIndex.value = 1;
                            break;
                        case 1:
                            if (i.value < words.value.size()) {
                                caseIndex.value = 2;
                            } else {
                                caseIndex.value = -1;
                            }
                            break;
                        case 2:
                            caseIndex.value = 3;
                            return new ValueResult<>(Core.listGet(words.value, i.value));
                        case 3:
                            i.value = i.value + 1;
                            caseIndex.value = 1;
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        return generated(fn);
    }

    static String stepped(Result<@Nullable String> r) {
        if (r instanceof ValueResult) {
            {
                @Nullable String subject = ((ValueResult<@Nullable String>) r).value;
                if (subject == null) {
                    return "null";
                } else {
                    return subject;
                }
            }
        } else {
            return "done";
        }
    }

    static <U extends Named> U loud(U u, String what) {
        console.log(what);
        return u;
    }

    static <U extends Named> String folded(U u) {
        loud(u, "subject");
        boolean a = true;
        String b = u.name;
        U subject2 = loud(u, "chain");
        String subject = subject2.name;
        String c = subject == null ? loud(u, "never").name : subject;
        return a + " " + b + " " + c;
    }

    static <U extends Named> String shownLoud(U u, boolean b) {
        String t = b + " ";
        U subject2 = loud(u, "shown");
        String subject = subject2.name;
        return t + (subject == null ? "none" : subject);
    }

    static <T extends @Nullable Object> List<T> listOf2(T a, T b) {
        return Core.<T>listOf(a, b);
    }

    static <T extends @Nullable Object> T lastOf(List<T> ls) {
        T last = Core.listGet(ls, ls.size() - 1);
        return last;
    }

    static <T extends @Nullable Object> T identity(T t) {
        return t;
    }

    static <T extends @Nullable Object> T relay(T t) {
        return identity(identity(t));
    }

    static <V> @Nullable V withDefault(@Nullable V x, @Nullable V y) {
        @Nullable V y2 = y != null ? y : x;
        return y2;
    }

    static <V> @Nullable V withDefault(@Nullable V x) {
        return FlatOptionsGlobal.<V>withDefault(x, null);
    }

    static <U> List<U> pairWith(U x, @Nullable U y) {
        U y2 = y != null ? y : x;
        return Core.<U>listOf(x, y2);
    }

    static <U> List<U> pairWith(U x) {
        return FlatOptionsGlobal.<U>pairWith(x, null);
    }

    static <U> U maybeWith(U x, @Nullable U y) {
        if (y == null) {
            return x;
        } else {
            return y;
        }
    }

    static <U> U maybeWith(U x) {
        return FlatOptionsGlobal.<U>maybeWith(x, null);
    }

    static <U> U ignoring(U x, @Nullable U y) {
        return x;
    }

    static <U> U ignoring(U x) {
        return FlatOptionsGlobal.<U>ignoring(x, null);
    }

    static @Nullable Integer maybeInt(int n) {
        if (n > 0) {
            return n;
        } else {
            return null;
        }
    }

    static @Nullable Integer logged(@Nullable Integer i, String what) {
        console.log(what);
        return i;
    }

    static String radixed(int n) {
        @Nullable Integer int32 = maybeInt(n);
        return int32 == null ? Integer.toString(5) : Integer.toString(5, int32);
    }

    static @Nullable List<Integer> maybeList(int n) {
        if (n > 0) {
            return List.<Integer>of(8);
        } else {
            return null;
        }
    }

    static String added(int n) {
        List<Integer> b = new ArrayList<>();
        b.add(1);
        b.add(2);
        {
            @Nullable Integer int32 = maybeInt(n);
            if (int32 == null) {
                b.add(9);
            } else {
                Core.listAdd(b, 9, int32);
            }
        }
        {
            @Nullable Integer subject = logged(7, "value");
            int int32 = subject == null ? 0 : subject;
            @Nullable Integer value = logged(null, "at");
            if (value == null) {
                b.add(int32);
            } else {
                Core.listAdd(b, int32, value);
            }
        }
        Core.listSplice(b, 1, 0, maybeList(n));
        return Core.listJoinInt(List.copyOf(b), ",", i -> Integer.toString(i));
    }

    static String spliced(int at, int count, int adding) {
        List<Integer> b = new ArrayList<>();
        b.add(1);
        b.add(2);
        b.add(3);
        List<Integer> removed = Core.listSplice(b, maybeInt(at), maybeInt(count), maybeList(adding));
        String joined = Core.listJoinInt(List.copyOf(b), ",", i -> Integer.toString(i));
        return joined + "/" + removed.size();
    }

    static @Nullable Integer maybeStart(String s, int n) {
        if (n > 0) {
            return Core.stringNext(s, 0);
        } else {
            return null;
        }
    }

    static @Nullable Double maybeTolerance(int n) {
        if (n > 0) {
            return 0.1;
        } else {
            return null;
        }
    }

    static @Nullable String maybeName(int n) {
        if (n > 0) {
            return "flat";
        } else {
            return null;
        }
    }

    static String others(int n) {
        @Nullable String name = maybeName(n);
        (name == null ? Core.getConsole(Logger.getLogger("flat_options")) : Core.getConsole(Logger.getLogger(name))).log("named " + (name == null ? "none" : name));
        List<Integer> b = new ArrayList<>();
        b.add(1);
        {
            List<Integer> listed = List.<Integer>of(5, 6);
            @Nullable Integer maybeInt3 = maybeInt(n);
            if (maybeInt3 == null) {
                Core.listAddAll(b, listed);
            } else {
                Core.listAddAll(b, listed, maybeInt3);
            }
        }
        long big = (long) 255;
        @Nullable Integer maybeInt2 = maybeInt(n * 16);
        String r64 = maybeInt2 == null ? Long.toString(big) : Long.toString(big, maybeInt2);
        int p32;
        try {
            @Nullable Integer value = maybeInt(n * 2);
            p32 = value == null ? Core.stringToInt("11") : Core.stringToInt("11", value);
        } catch (RuntimeException ignored) {
            p32 = -1;
        }
        long p64;
        try {
            @Nullable Integer int32 = maybeInt(n * 2);
            p64 = int32 == null ? Core.stringToInt64("11") : Core.stringToInt64("11", int32);
        } catch (RuntimeException ignored2) {
            p64 = big;
        }
        String s = "abab";
        @Nullable Integer stringIndex = maybeStart(s, n);
        int found = stringIndex == null ? s.indexOf("a") : s.indexOf("a", stringIndex);
        int at = found >= 0 ? Core.stringCountBetween(s, 0, found) : -1;
        boolean near = Core.float64Near(1.0, 1.05, maybeTolerance(n), maybeTolerance(n - 1));
        return Core.listJoinInt(List.copyOf(b), ",", i -> Integer.toString(i)) + " " + r64 + " " + p32 + " " + Long.toString(p64) + " " + at + " " + near;
    }

    static @Nullable Integer eitherInt(@Nullable Integer a, @Nullable Integer b) {
        if (a == null) {
            return b;
        } else {
            return a;
        }
    }

    static <V> @Nullable V lookup(Map<String, @Nullable V> m, String k, @Nullable V fallback) {
        return m.getOrDefault(k, fallback);
    }

    static <V> @Nullable V picked(Pick<V> p, @Nullable V a, @Nullable V b) {
        return p.apply(a, b);
    }

    static <W extends Named> String nameHeld(Holder<@Nullable W> h) {
        {
            @Nullable W subject2 = h.get();
            @Nullable String subject = subject2 == null ? null : subject2.name;
            if (subject == null) {
                return "none";
            } else {
                return subject;
            }
        }
    }

    static <V extends Named> String sourceName(Source<V> s) {
        {
            @Nullable V subject2 = s.get();
            @Nullable String subject = subject2 == null ? null : subject2.name;
            if (subject == null) {
                return "none";
            } else {
                return subject;
            }
        }
    }

    static <U, W extends U> @Nullable U upFormal(@Nullable W w) {
        return w;
    }

    static <V, W extends V> @Nullable V upNullableFormal(@Nullable W w) {
        return w;
    }

    static <W extends Titled, U extends W> @Nullable Titled upTitled(@Nullable U u) {
        return u;
    }

    static void setSeven(Slot<@Nullable Integer> s) {
        s.setValue(7);
    }

    static <U> Function<U, @Nullable U> same(Function<U, @Nullable U> f) {
        return f;
    }

    static {
        console = Core.getConsole(Logger.getLogger("flat_options"));
        @Nullable String part = firstOrNull(List.<String>of());
        String t = (part == null ? "null" : part) + " ";
        @Nullable String part2 = firstOrNull(List.<String>of("foo"));
        console.log(t + (part2 == null ? "null" : part2));
        List<Named> noNameds = List.<Named>of();
        @Nullable Named oneNamed = firstOrNull(List.<Named>of(new Named("n")));
        @Nullable Named subject2 = firstOrNull(noNameds);
        @Nullable String subject = subject2 == null ? null : subject2.name;
        String t2 = (subject == null ? "none" : subject) + " ";
        @Nullable String subject3 = oneNamed == null ? null : oneNamed.name;
        String t3 = t2 + (subject3 == null ? "none" : subject3) + " ";
        @Nullable Integer subject4 = firstOrNull(List.<Integer>of(3));
        console.log(t3 + (subject4 == null ? -1 : subject4));
        String t4 = notNull(new Named("n")) + " " + nameOr(new Named("o"), new Named("p")) + " ";
        @Nullable String subject5 = nameOf(new Named("q"));
        console.log(t4 + (subject5 == null ? "none" : subject5) + " " + nameOrElse(new Named("r"), "s"));
        console.log(branched(new Named("b")));
        console.log(new Keep<Integer>(1).has() + " " + new Keep<Integer>(1).or(2) + " " + checked(1, 2) + " " + checked(true, false) + " " + checked(1.5, 2.5));
        console.log(heldName(new Named("t")) + " " + keptName(new Named("v"), "v") + " " + keptName(new Named("w"), "x"));
        console.log(guarded("g") + " " + sumOr(1, 2) + " " + isCounted() + " " + orCounted() + " " + andCounted() + " " + countedPast(1));
        console.log(indexed("ab", 0) + " " + reads(new Named("r"), 1, 2L, 2.5, true) + " " + looped(1, 1.5));
        @Nullable String part3 = FlatOptionsGlobal.<String>eitherOr(null, "b");
        String t5 = (part3 == null ? "null" : part3) + " ";
        @Nullable String part4 = eitherOr("a", "b");
        String t6 = t5 + (part4 == null ? "null" : part4) + " ";
        @Nullable Integer subject6 = FlatOptionsGlobal.<Integer>eitherOr(null, null);
        console.log(t6 + (subject6 == null ? -1 : subject6));
        console.log(FlatOptionsGlobal.<String>isNull(null) + " " + isNull("a") + " " + isNull("a"));
        console.log(FlatOptionsGlobal.<Integer>isNull(null) + " " + isNull(1) + " " + isNull(1));
        console.log(FlatOptionsGlobal.<Named>isNull(null) + " " + isNull(new Named("n")));
        @Nullable String subject7 = FlatOptionsGlobal.<String>orElse(null, "y");
        String t7 = (subject7 == null ? "null" : subject7) + " ";
        @Nullable String part5 = orElse("x", "y");
        String t8 = t7 + (part5 == null ? "null" : part5) + " ";
        @Nullable Integer subject8 = FlatOptionsGlobal.<Integer>orElse(null, 2);
        console.log(t8 + (subject8 == null ? -1 : subject8));
        console.log("firstNonNull: " + FlatOptionsGlobal.<String, String>firstNonNull(Core.<@Nullable String>listOf(null, null, "foo", "bar")));
        List<@Nullable Integer> maybeInts = Core.<@Nullable Integer>listOf(null, 4);
        console.log((FlatOptionsGlobal.<Integer, Integer>firstNonNull(maybeInts) + 1) + " " + FlatOptionsGlobal.<Named, Named>firstNonNull(Core.<@Nullable Named>listOf(new Named("m"))).name);
        console.log(describe(new Crate()) + " " + FlatOptionsGlobal.<Crate>describe(null) + " " + FlatOptionsGlobal.<Crate, Crate>describeBoth(new Crate()));
        console.log(FlatOptionsGlobal.<Crate, Crate>throughA(new Crate()) + " " + FlatOptionsGlobal.<Crate, Crate>after(new Crate()) + " " + FlatOptionsGlobal.<Crate, Crate>after(null));
        console.log(label(new Tin()) + " " + FlatOptionsGlobal.<Tin, Tin>labelVia(new Tin()) + " " + FlatOptionsGlobal.<Tin>maybeLabel(null) + " " + maybeLabel(new Tin()));
        @Nullable Integer noInt = null;
        List<@Nullable Integer> chained = chain(noInt, 1, 2);
        List<@Nullable Integer> forwards = forward(3, 4, noInt);
        int written = sides(noInt, noInt, 5);
        int inferred = sides(noInt, noInt, 6);
        int nulled = sides(null, noInt, 7);
        String t9 = chained.size() + " ";
        @Nullable Integer subject9 = Core.listGet(chained, 0);
        String t10 = t9 + (subject9 == null ? -1 : subject9) + " ";
        @Nullable Integer subject10 = Core.listGet(forwards, 2);
        console.log(t10 + (subject10 == null ? -1 : subject10) + " " + written + " " + inferred + " " + nulled);
        List<@Nullable String> words = Core.<@Nullable String>listOf("a", null, "c");
        Function<@Nullable String, @Nullable String> fn = w -> {
            if (w == null) {
                return null;
            } else {
                return w + "!";
            }
        };
        List<@Nullable String> marked = Core.listMapObjToObj(words, fn);
        String shown = Core.listJoinObj(marked, ",", FlatOptionsGlobal::orNull);
        @Nullable String noWord = null;
        BiFunction<@Nullable String, @Nullable String, @Nullable String> fn2 = (acc, w) -> {
            if (w == null) {
                return acc;
            } else {
                return w;
            }
        };
        @Nullable String lastWord = Core.listedReduceObjToObj(words, noWord, fn2::apply);
        List<@Nullable String> present = Core.listFilterObj(words, w -> w != null);
        console.log(shown + " " + (lastWord == null ? "null" : lastWord) + " " + present.size() + " " + FlatOptionsGlobal.<String, String>firstNonNull(marked));
        Generator<@Nullable String> steps = maybeWords();
        String step1 = stepped(steps.get());
        String step2 = stepped(steps.get());
        String step3 = stepped(steps.get());
        console.log(step1 + " " + step2 + " " + step3);
        console.log(folded(new Named("n")));
        console.log(shownLoud(new Named("s"), true));
        List<@Nullable String> maybes = FlatOptionsGlobal.<@Nullable String>listOf2(null, "a");
        String t11 = maybes.size() + " ";
        @Nullable String subject11 = lastOf(maybes);
        String t12 = t11 + (subject11 == null ? "null" : subject11) + " ";
        @Nullable Integer subject12 = lastOf(FlatOptionsGlobal.<@Nullable Integer>listOf2(1, null));
        console.log(t12 + (subject12 == null ? -1 : subject12) + " " + lastOf(listOf2(2, 3)));
        List<Optional<?>> empties = listOf2(Optional.empty(), Optional.empty());
        @Nullable Optional<?> maybeEmpty = FlatOptionsGlobal.<Optional<?>>eitherOr(null, Optional.empty());
        console.log(empties.size() + " " + (maybeEmpty != null) + " " + (firstOrNull(List.<Optional<?>>of()) == null) + " " + isNull(Optional.empty()));
        List<@Nullable String> firsts = listOf2(firstOrNull(List.<String>of("p")), firstOrNull(List.<String>of()));
        String t13 = firsts.size() + " ";
        @Nullable String subject13 = relay(Core.listGet(firsts, 0));
        String t14 = t13 + (subject13 == null ? "null" : subject13) + " ";
        @Nullable String subject14 = relay(Core.listGet(firsts, 1));
        console.log(t14 + (subject14 == null ? "null" : subject14) + " " + (Core.listGet(firsts, 1) == null));
        @Nullable String subject15 = FlatOptionsGlobal.<String>eitherOr(firstOrNull(List.<String>of()), firstOrNull(List.<String>of("q")));
        console.log(subject15 == null ? "null" : subject15);
        Box<@Nullable String> boxed = new Box<@Nullable String>(null);
        Box<@Nullable String> innerBox = new Box<@Nullable String>(firstOrNull(List.<String>of("r")));
        Box<Box<@Nullable String>> boxedBox = new Box<Box<@Nullable String>>(innerBox);
        @Nullable String subject16 = boxed.get();
        String t15 = (subject16 == null ? "null" : subject16) + " ";
        @Nullable String subject17 = boxedBox.get().get();
        console.log(t15 + (subject17 == null ? "null" : subject17));
        @Nullable String noString = null;
        @Nullable String subject18 = FlatOptionsGlobal.<String>withDefault("a", noString);
        String t16 = (subject18 == null ? "null" : subject18) + " ";
        @Nullable String subject19 = withDefault("a", "b");
        String t17 = t16 + (subject19 == null ? "null" : subject19) + " ";
        @Nullable String subject20 = withDefault("a");
        console.log(t17 + (subject20 == null ? "null" : subject20));
        @Nullable Integer subject21 = FlatOptionsGlobal.<Integer>withDefault(1, null);
        String t18 = (subject21 == null ? -1 : subject21) + " ";
        @Nullable String subject22 = withDefault("c");
        console.log(t18 + (subject22 == null ? "null" : subject22));
        List<String> dd = pairWith("d");
        List<String> de = pairWith("d", "e");
        List<String> df = FlatOptionsGlobal.<String>pairWith("f", null);
        List<String> dg = FlatOptionsGlobal.<String>pairWith("f", noString);
        String t19 = Core.listGet(dd, 0) + Core.listGet(dd, 1) + " " + Core.listGet(de, 0) + Core.listGet(de, 1) + " " + Core.listGet(df, 0) + Core.listGet(df, 1) + " " + Core.listGet(dg, 0) + Core.listGet(dg, 1) + " ";
        @Nullable String subject23 = FlatOptionsGlobal.<String>withDefault("v", noString);
        console.log(t19 + (subject23 == null ? "null" : subject23));
        console.log(maybeWith("g") + " " + maybeWith("g", "h") + " " + FlatOptionsGlobal.<Integer>maybeWith(1, null) + " " + ignoring("i") + " " + ignoring(2, 3));
        String t20 = radixed(0) + " " + radixed(2) + " ";
        @Nullable Integer subject24 = logged(5, "receiver");
        int int32 = subject24 == null ? 0 : subject24;
        @Nullable Integer value = logged(null, "radix");
        console.log(t20 + (value == null ? Integer.toString(int32) : Integer.toString(int32, value)));
        console.log(added(0) + " " + added(1));
        console.log(spliced(1, -1, 1) + " " + spliced(-1, 1, 1) + " " + spliced(1, 1, -1) + " " + spliced(2, 0, 1));
        console.log(others(0) + " " + others(1));
        List<Cell<Integer>> cells = List.<Cell<Integer>>of(new Cell<Integer>(null), new Cell<Integer>(1));
        Core.listGet(cells, 0).held = null;
        @Nullable Integer old = Core.listGet(cells, 1).swap(null);
        List<@Nullable Integer> heldNow = Core.listMapObjToObj(cells, c -> c.held);
        String t21 = (old == null ? -1 : old) + " ";
        @Nullable Integer subject25 = Core.listGet(cells, 1).held;
        String t22 = t21 + (subject25 == null ? -1 : subject25) + " " + heldNow.size() + " ";
        @Nullable Integer subject26 = eitherInt(null, 3);
        String t23 = t22 + (subject26 == null ? -1 : subject26) + " ";
        @Nullable Integer subject27 = lastOf(FlatOptionsGlobal.<@Nullable Integer>listOf2(2, null));
        console.log(t23 + (subject27 == null ? -1 : subject27));
        Map<String, @Nullable String> byKey = Core.mapConstructor(List.<Entry<String, @Nullable String>>of(new SimpleImmutableEntry<String, @Nullable String>("a", null), new SimpleImmutableEntry<String, @Nullable String>("b", "x")));
        @Nullable String fromA = lookup(byKey, "a", "f");
        @Nullable String fromB = FlatOptionsGlobal.<String>lookup(byKey, "b", null);
        @Nullable String fromC = lookup(byKey, "c", "f");
        Pick<String> fn5 = (a, b) -> {
            if (a == null) {
                return b;
            } else {
                return a;
            }
        };
        Pick<String> firstOf = fn5;
        @Nullable String picked1 = FlatOptionsGlobal.<String>picked(firstOf, null, "y");
        @Nullable String picked2 = FlatOptionsGlobal.<String>picked(firstOf, "z", null);
        @Nullable String picked3 = FlatOptionsGlobal.<String>picked(firstOf, null, null);
        @Nullable String part6 = fromA;
        String t24 = (part6 == null ? "null" : part6) + " ";
        @Nullable String part7 = fromB;
        String t25 = t24 + (part7 == null ? "null" : part7) + " ";
        @Nullable String part8 = fromC;
        String t26 = t25 + (part8 == null ? "null" : part8) + " ";
        @Nullable String part9 = picked1;
        String t27 = t26 + (part9 == null ? "null" : part9) + " ";
        @Nullable String part10 = picked2;
        String t28 = t27 + (part10 == null ? "null" : part10) + " ";
        @Nullable String part11 = picked3;
        console.log(t28 + (part11 == null ? "null" : part11));
        console.log(nameHeld(new C5<Named>(null)) + " " + nameHeld(new C5<Named>(new Named("w"))) + " " + nameHeld(new C5<Named>(new Named("v"))));
        Source<Named> fixedNone = new Fixed(null);
        Source<Named> fixedA = new Fixed(new Named("a"));
        console.log(sourceName(fixedNone) + " " + sourceName(fixedA) + " " + fixedNone.put(null) + " " + fixedA.put(new Named("b")));
        Picker picker = new Picker();
        String t29 = sourceName(new Passing<Named>(null)) + " " + sourceName(new Passing<Named>(new Named("c"))) + " ";
        @Nullable Integer subject28 = picker.<Integer>pick(null, 1);
        String t30 = t29 + (subject28 == null ? -1 : subject28) + " ";
        @Nullable String part12 = picker.pick("d", "e");
        console.log(t30 + (part12 == null ? "null" : part12));
        @Nullable Titled noTitled = FlatOptionsGlobal.<Crate, Crate>upTitled(null);
        @Nullable Titled titled = FlatOptionsGlobal.<Crate, Crate>upTitled(new Crate());
        @Nullable Integer subject29 = FlatOptionsGlobal.<Integer, Integer>upFormal(null);
        String t31 = (subject29 == null ? -1 : subject29) + " ";
        @Nullable Integer subject30 = FlatOptionsGlobal.<Integer, Integer>upFormal(2);
        String t32 = t31 + (subject30 == null ? -1 : subject30) + " ";
        @Nullable Integer subject31 = FlatOptionsGlobal.<Integer, Integer>upNullableFormal(null);
        String t33 = t32 + (subject31 == null ? -1 : subject31) + " ";
        @Nullable Integer subject32 = FlatOptionsGlobal.<Integer, Integer>upNullableFormal(3);
        String t34 = t33 + (subject32 == null ? -1 : subject32) + " " + (noTitled == null) + " ";
        @Nullable String subject33 = titled == null ? null : titled.title();
        console.log(t34 + (subject33 == null ? "-" : subject33));
        Slot<@Nullable Integer> slot = new IntSlot(1);
        @Nullable Integer nextInt = slot.getValue() == null ? Integer.valueOf(1) : null;
        slot.setValue(nextInt);
        @Nullable Integer subject34 = slot.getValue();
        int slotted = subject34 == null ? -1 : subject34;
        setSeven(slot);
        Function<String, @Nullable String> fn6 = s -> {
            if (s.isEmpty()) {
                return null;
            } else {
                return s + "!";
            }
        };
        Function<String, @Nullable String> shout = fn6;
        {
            int i = 0;
            while (i < 200000) {
                shout = same(shout);
                i = i + 1;
            }
        }
        String t35 = slotted + " ";
        @Nullable Integer subject35 = slot.getValue();
        String t36 = t35 + (subject35 == null ? -1 : subject35) + " ";
        @Nullable String subject36 = shout.apply("a");
        String t37 = t36 + (subject36 == null ? "null" : subject36) + " ";
        @Nullable String subject37 = shout.apply("");
        console.log(t37 + (subject37 == null ? "null" : subject37));
        List<@Nullable String> nothing = Core.<@Nullable String>listOf((String) null);
        console.log("before");
        console.log(FlatOptionsGlobal.<String, String>firstNonNull(nothing));
        console.log("after");
    }
}
