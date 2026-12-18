package flat_options;

import java.util.List;
import java.util.Optional;
import java.util.function.BiFunction;
import java.util.function.Function;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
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
        return true + " " + false + " " + u.name;
    }

    static <U extends Named> String nameOr(U u, U fallback) {
        return u.name + "/" + fallback.name;
    }

    static <U extends Named> @Nullable String nameOf(U u) {
        return u.name;
    }

    static <U extends Named> String nameOrElse(U u, String fallback) {
        return u.name + "/" + fallback;
    }

    static <U extends Named> String heldName(U u) {
        String name = u.name;
        boolean empty = name.isEmpty();
        return true + " " + empty + " " + u.name;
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

    static int sumOr(int i, int j) {
        return i + j;
    }

    static int counted() {
        console.log("counted");
        return 1;
    }

    static boolean isCounted() {
        counted();
        return true;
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

    static @Nullable Integer eitherInt(@Nullable Integer a, @Nullable Integer b) {
        if (a == null) {
            return b;
        } else {
            return a;
        }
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
        console.log(heldName(new Named("t")) + " " + keptName(new Named("v"), "v") + " " + keptName(new Named("w"), "x"));
        console.log(sumOr(1, 2) + " " + isCounted());
        @Nullable String part3 = eitherOr(null, "b");
        String t5 = (part3 == null ? "null" : part3) + " ";
        @Nullable String part4 = eitherOr("a", "b");
        String t6 = t5 + (part4 == null ? "null" : part4) + " ";
        @Nullable Integer subject6 = eitherOr(null, null);
        console.log(t6 + (subject6 == null ? -1 : subject6));
        console.log(isNull(null) + " " + isNull("a") + " " + isNull("a"));
        console.log(isNull(null) + " " + isNull(1) + " " + isNull(1));
        console.log(isNull(null) + " " + isNull(new Named("n")));
        @Nullable String subject7 = orElse(null, "y");
        String t7 = (subject7 == null ? "null" : subject7) + " ";
        @Nullable String part5 = orElse("x", "y");
        String t8 = t7 + (part5 == null ? "null" : part5) + " ";
        @Nullable Integer subject8 = orElse(null, 2);
        console.log(t8 + (subject8 == null ? -1 : subject8));
        console.log("firstNonNull: " + firstNonNull(Core.<@Nullable String>listOf(null, null, "foo", "bar")));
        List<@Nullable Integer> maybeInts = Core.<@Nullable Integer>listOf(null, 4);
        console.log((firstNonNull(maybeInts) + 1) + " " + firstNonNull(Core.<@Nullable Named>listOf(new Named("m"))).name);
        console.log(describe(new Crate()) + " " + describe(null) + " " + describeBoth(new Crate()));
        console.log(label(new Tin()) + " " + labelVia(new Tin()) + " " + maybeLabel(null) + " " + maybeLabel(new Tin()));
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
        console.log(shown + " " + (lastWord == null ? "null" : lastWord) + " " + present.size() + " " + firstNonNull(marked));
        List<@Nullable String> maybes = listOf2(null, "a");
        String t11 = maybes.size() + " ";
        @Nullable String subject11 = lastOf(maybes);
        String t12 = t11 + (subject11 == null ? "null" : subject11) + " ";
        @Nullable Integer subject12 = lastOf(listOf2(1, null));
        console.log(t12 + (subject12 == null ? -1 : subject12) + " " + lastOf(listOf2(2, 3)));
        List<Optional<?>> empties = listOf2(Optional.empty(), Optional.empty());
        @Nullable Optional<?> maybeEmpty = eitherOr(null, Optional.empty());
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
        @Nullable Integer subject21 = withDefault(1, null);
        String t18 = (subject21 == null ? -1 : subject21) + " ";
        @Nullable String subject22 = withDefault("c");
        console.log(t18 + (subject22 == null ? "null" : subject22));
        List<String> dd = pairWith("d");
        List<String> de = pairWith("d", "e");
        List<String> df = pairWith("f", null);
        console.log(Core.listGet(dd, 0) + Core.listGet(dd, 1) + " " + Core.listGet(de, 0) + Core.listGet(de, 1) + " " + Core.listGet(df, 0) + Core.listGet(df, 1));
        List<Cell<Integer>> cells = List.<Cell<Integer>>of(new Cell<Integer>(0), new Cell<Integer>(1));
        Core.listGet(cells, 0).held = null;
        @Nullable Integer old = Core.listGet(cells, 1).swap(null);
        List<@Nullable Integer> heldNow = Core.listMapObjToObj(cells, c -> c.held);
        String t19 = (old == null ? -1 : old) + " ";
        @Nullable Integer subject23 = Core.listGet(cells, 1).held;
        String t20 = t19 + (subject23 == null ? -1 : subject23) + " " + heldNow.size() + " ";
        @Nullable Integer subject24 = eitherInt(null, 3);
        String t21 = t20 + (subject24 == null ? -1 : subject24) + " ";
        @Nullable Integer subject25 = lastOf(listOf2(2, null));
        console.log(t21 + (subject25 == null ? -1 : subject25));
        List<@Nullable String> nothing = Core.<@Nullable String>listOf((String) null);
        console.log("before");
        console.log(firstNonNull(nothing));
        console.log("after");
    }
}
