package functions;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.Optional;
import java.util.function.BiFunction;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;
import java.util.function.DoubleBinaryOperator;
import java.util.function.DoubleConsumer;
import java.util.function.DoubleFunction;
import java.util.function.DoublePredicate;
import java.util.function.DoubleSupplier;
import java.util.function.DoubleToIntFunction;
import java.util.function.DoubleToLongFunction;
import java.util.function.DoubleUnaryOperator;
import java.util.function.Function;
import java.util.function.IntBinaryOperator;
import java.util.function.IntConsumer;
import java.util.function.IntFunction;
import java.util.function.IntPredicate;
import java.util.function.IntSupplier;
import java.util.function.IntToDoubleFunction;
import java.util.function.IntToLongFunction;
import java.util.function.IntUnaryOperator;
import java.util.function.LongBinaryOperator;
import java.util.function.LongConsumer;
import java.util.function.LongFunction;
import java.util.function.LongPredicate;
import java.util.function.LongSupplier;
import java.util.function.LongToDoubleFunction;
import java.util.function.LongToIntFunction;
import java.util.function.LongUnaryOperator;
import java.util.function.ObjDoubleConsumer;
import java.util.function.ObjIntConsumer;
import java.util.function.ObjLongConsumer;
import java.util.function.Predicate;
import java.util.function.Supplier;
import java.util.function.ToDoubleBiFunction;
import java.util.function.ToDoubleFunction;
import java.util.function.ToIntBiFunction;
import java.util.function.ToIntFunction;
import java.util.function.ToLongBiFunction;
import java.util.function.ToLongFunction;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.LateInit;
import temper.core.Nullable;

public final class FunctionsGlobal {
    private FunctionsGlobal() {}

    static final Console console;
    static final List<Integer> ns;
    static final Map<String, Integer> named;
    static String seen;
    static int consumed;
    static volatile Tally tallyNow;
    static volatile int tallies;
    static final IntPredicate selfCalled;
    static final IntPredicate oddAtTop;
    static final IntPredicate evenAtTop;
    static volatile int voided;

    static Counter makeCounter(int start) {
        class CountCell {
            int value;
        }
        final CountCell count = new CountCell();
        count.value = start;
        Counter fn = () -> {
            count.value = count.value + 1;
            return count.value;
        };
        return fn;
    }

    static IntOp twice(IntOp f) {
        return x -> f.apply(f.apply(x));
    }

    static int applyTo(IntOp f, int x) {
        return f.apply(x);
    }

    static int addOne(int x) {
        return x + 1;
    }

    static void drive(int steps, Supplier<Generator<Optional<? super Object>>> body) {
        Generator<Optional<? super Object>> g = body.get();
        {
            int s = 0;
            while (s < steps) {
                g.get();
                s = s + 1;
            }
        }
    }

    static int sumFrom(List<Integer> xs, int least) {
        int sum = 0;
        {
            int length = xs.size();
            int i = 0;
            while (i < length) {
                int x = Core.listGet(xs, i);
                i = i + 1;
                if (x < least) {
                    continue;
                }
                sum = sum + x;
            }
        }
        return sum;
    }

    static int doubles(String s) {
        int n = 0;
        int end = s.length();
        {
            int i = 0;
            int prev = i;
            while (Integer.compare(i, end) < 0) {
                if (Integer.compare(prev, i) < 0 && Core.stringGet(s, prev) == Core.stringGet(s, i)) {
                    n = n + 1;
                }
                prev = i;
                i = Core.stringNext(s, i);
            }
        }
        return n;
    }

    static int climb(int x) {
        int d;
        if (x == 0) {
            class DownGroup {
                int down(int n) {
                    if (n <= x) {
                        return 0;
                    } else {
                        return down(n - 1) + 1;
                    }
                }
            }
            DownGroup downGroup = new DownGroup();
            IntUnaryOperator down = downGroup::down;
            d = down.applyAsInt(3);
        } else {
            return -1;
        }
        d = d + 1;
        if (d == 4) {
            int top = d + 1;
            class UpGroup {
                int up(int n) {
                    if (n >= top) {
                        return n;
                    } else {
                        return up(n + 1);
                    }
                }
            }
            UpGroup upGroup = new UpGroup();
            IntUnaryOperator up = upGroup::up;
            return up.applyAsInt(d);
        } else {
            return d;
        }
    }

    static IntOp parity(int limit) {
        class CallsCell {
            int value;
        }
        final CallsCell calls = new CallsCell();
        calls.value = 0;
        class IsEvenGroup {
            boolean isEven(int n) {
                calls.value = calls.value + 1;
                if (n == 0) {
                    return true;
                } else {
                    return isOdd(n - 1);
                }
            }

            boolean isOdd(int n2) {
                if (n2 != 0) {
                    return isEven(n2 - 1);
                } else {
                    return false;
                }
            }
        }
        IsEvenGroup isEvenGroup = new IsEvenGroup();
        IntPredicate isEven = isEvenGroup::isEven;
        IntOp fn3 = n3 -> {
            if (n3 <= limit && isEven.test(n3)) {
                return calls.value;
            } else {
                return -calls.value;
            }
        };
        return fn3;
    }

    static Counter escaping(int seed) {
        class VCell {
            int value;
        }
        final VCell v = new VCell();
        v.value = seed;
        class PingGroup {
            Counter ping(int n) {
                if (n <= 0) {
                    Counter fn2 = () -> {
                        v.value = v.value + 1;
                        return pong(v.value);
                    };
                    return fn2;
                } else {
                    return ping(n - 1);
                }
            }

            int pong(int k) {
                v.value = v.value + 1;
                return k * 2;
            }
        }
        PingGroup pingGroup = new PingGroup();
        IntFunction<Counter> ping = pingGroup::ping;
        return ping.apply(3);
    }

    static boolean stringIsPalindrome(String s) {
        int i = 0;
        int j = s.length();
        while (Integer.compare(i, j) < 0) {
            j = Core.stringPrev(s, j);
            if (Core.stringGet(s, i) != Core.stringGet(s, j)) {
                return false;
            }
            i = Core.stringNext(s, i);
        }
        return true;
    }

    static int intOrZero(@Nullable Integer n) {
        if (n == null) {
            return 0;
        } else {
            return n;
        }
    }

    static <T extends @Nullable Object> T listFirstOr(List<T> ls, T d) {
        if (ls.isEmpty()) {
            return d;
        } else {
            return Core.listGet(ls, 0);
        }
    }

    static String stringPadded(String s, int n, @Nullable String fill) {
        String fill2 = fill != null ? fill : ".";
        String out = s;
        {
            int i = 0;
            while (i < n) {
                out = out + fill2;
                i = i + 1;
            }
        }
        return out;
    }

    static String stringPadded(String s, int n) {
        return stringPadded(s, n, null);
    }

    static String gatePassed(Gate g, String s) {
        return s + " " + g.allows(1);
    }

    static <T extends @Nullable Object, O extends @Nullable Object> O listFirstThrough(List<T> ls, Function<T, O> f) {
        return f.apply(Core.listGet(ls, 0));
    }

    static List<Integer> kept(List<Integer> xs, IntPredicate keep) {
        return Core.listFilterInt(xs, keep);
    }

    static List<Integer> ordered(List<Integer> xs, Comparator<Integer> order) {
        return Core.listSortedInt(xs, order::compare);
    }

    static int summed(List<Integer> xs, IntBinaryOperator add) {
        return Core.listedReduceIntToInt(xs, 0, add);
    }

    static List<String> shown(Map<String, Integer> m, BiFunction<String, Integer, String> show) {
        return Core.mappedToListWith(m, show);
    }

    static void visited(Map<String, Integer> m, ObjIntConsumer<String> see) {
        Core.mappedForEach(m, see::accept);
    }

    static int backwards(int a, int b) {
        return b - a;
    }

    static int orZero(@Nullable Integer n) {
        if (n == null) {
            return 0;
        } else {
            return n;
        }
    }

    static int orLess(MaybeInt m, int n) {
        {
            @Nullable Integer subject = m.apply(n);
            if (subject == null) {
                return -1;
            } else {
                return subject;
            }
        }
    }

    static List<Double> scaleAll(List<Double> xs, DoubleUnaryOperator f) {
        return Core.listMapDoubleToDouble(xs, f);
    }

    static List<Integer> sizeAll(List<String> xs, ToIntFunction<String> f) {
        return Core.listMapObjToInt(xs, f);
    }

    static List<String> nameAll(List<Integer> xs, IntFunction<String> f) {
        return Core.listMapIntToObj(xs, f);
    }

    static List<Double> halveAll(List<Integer> xs, IntToDoubleFunction f) {
        return Core.listMapIntToDouble(xs, f);
    }

    static <T extends @Nullable Object> T mapTwice(Function<T, T> f, T x) {
        return f.apply(f.apply(x));
    }

    static DoubleUnaryOperator scaler(double k) {
        return x -> x * k;
    }

    static int bumpWith(int n, @Nullable Function<Integer, Integer> f) {
        IntUnaryOperator f2 = f != null ? f::apply : FunctionsGlobal::addOne;
        return f2.applyAsInt(n);
    }

    static int bumpWith(int n) {
        return bumpWith(n, null);
    }

    static DoublePredicate orNever(@Nullable Predicate<Double> maybe) {
        if (maybe == null) {
            return x -> false;
        } else {
            return maybe::test;
        }
    }

    static void primitiveRoles() {
        IntUnaryOperator incr = FunctionsGlobal::addOne;
        DoubleUnaryOperator doubleIt = scaler(2.0);
        LongUnaryOperator wide = n -> n * 3L;
        DoublePredicate tiny = x -> Double.compare(x, 1.0) < 0;
        IntSupplier three = () -> 3;
        DoubleSupplier half = () -> 0.5;
        BooleanSupplier yes = () -> true;
        class TallyCell {
            int value;
        }
        final TallyCell tally = new TallyCell();
        tally.value = 0;
        IntConsumer count = n2 -> {
            tally.value = tally.value + n2;
        };
        DoubleBinaryOperator times = (a, x2) -> a * x2;
        ToIntBiFunction<String, Integer> keyed = (k, v) -> v * 10;
        class NotesCell {
            @LateInit String value;
        }
        final NotesCell notes = new NotesCell();
        notes.value = "";
        ObjIntConsumer<String> note = (k2, v2) -> {
            notes.value = notes.value + k2 + v2;
        };
        List<Double> floats = List.<Double>of(0.5, 1.5, 2.0);
        {
            int length = ns.size();
            int i = 0;
            while (i < length) {
                int item = Core.listGet(ns, i);
                i = i + 1;
                count.accept(item);
            }
        }
        Core.mappedForEach(named, note::accept);
        List<Double> scaled = scaleAll(floats, doubleIt);
        ToIntFunction<String> fn10 = s -> {
            if (s.equals("c")) {
                return 1;
            } else {
                return 2;
            }
        };
        List<Integer> sizes = sizeAll(List.<String>of("ab", "c"), fn10);
        List<String> names = nameAll(List.<Integer>of(1, 2), n3 -> "n" + n3);
        List<Double> halves = halveAll(List.<Integer>of(1, 3), n4 -> (double) n4 * 0.5);
        console.log("primitive " + Core.float64ToString(Core.listGet(scaled, 2)) + " " + Core.listGet(sizes, 0) + " " + Core.listGet(names, 1) + " " + Core.float64ToString(Core.listGet(halves, 1)) + " " + mapTwice(incr::applyAsInt, 3) + " " + Core.float64ToString(mapTwice(doubleIt::applyAsDouble, 1.5)) + " " + applyTo(incr::applyAsInt, 1) + " " + Long.toString(wide.applyAsLong(2L)));
        console.log("primitive " + Core.listFilterDouble(floats, tiny).size() + " " + three.getAsInt() + " " + Core.float64ToString(half.getAsDouble()) + " " + yes.getAsBoolean() + " " + tally.value + " " + Core.float64ToString(Core.listedReduceDoubleToDouble(floats, 1.0, times)) + " " + Core.listGet(Core.mappedToListWith(named, keyed::applyAsInt), 1) + " " + notes.value);
        List<Function<Double, Double>> scalers = List.<Function<Double, Double>>of(doubleIt::applyAsDouble, scaler(3.0)::applyAsDouble);
        @Nullable Predicate<Double> maybeTiny = tiny::test;
        DoublePredicate tinyAgain = orNever(maybeTiny);
        List<Double> kept = Core.listFilterDouble(floats, maybeTiny == null ? (x3 -> true) : maybeTiny::test);
        console.log("held " + Core.float64ToString(Core.listGet(scalers, 1).apply(2.0)) + " " + Core.float64ToString(Core.listGet(scaleAll(floats, Core.listGet(scalers, 0)::apply), 1)) + " " + bumpWith(1) + " " + bumpWith(2, incr::applyAsInt) + " " + tinyAgain.test(0.5) + " " + Core.listFilterDouble(floats, tinyAgain).size() + " " + orNever(null).test(0.5) + " " + kept.size());
        List<Predicate<Double>> checks = List.<Predicate<Double>>of(maybeTiny == null ? (x4 -> true) : maybeTiny::test, tiny::test);
        List<Function<Integer, Integer>> bumps = List.<Function<Integer, Integer>>of(x5 -> x5 + 1);
        console.log("listed " + Core.listGet(checks, 0).test(0.5) + " " + Core.listFilterDouble(floats, Core.listGet(checks, 1)::test).size() + " " + Core.listGet(bumps, 0).apply(2));
    }

    static <T extends @Nullable Object> T applied(Function<T, T> f, T x) {
        return f.apply(x);
    }

    static boolean tinyOrNot(@Nullable Predicate<Double> p) {
        if (p != null) {
            return p.test(0.5);
        } else {
            return false;
        }
    }

    static void retally() {
        tallyNow = new Tally(2);
    }

    static Tally nextTally() {
        synchronized (FunctionsGlobal.class) {
            tallies = tallies + 1;
        }
        return new Tally(tallies * 10);
    }

    static String boundLocal() {
        Tally t = new Tally(3);
        Tally receiver = t;
        Counter g = () -> receiver.get();
        t = new Tally(4);
        return g.apply() + " " + t.get();
    }

    static int factorialOf(int n) {
        if (n <= 1) {
            return 1;
        } else {
            return n * factorialOf(n - 1);
        }
    }

    public static int halfOf(int x) {
        return x / 2;
    }

    static int untypedLocal() {
        IntUnaryOperator thrice = x -> x * 3;
        class CountDownGroup {
            int countDown(int n) {
                if (n <= 0) {
                    return 0;
                } else {
                    return countDown(n - 1) + 2;
                }
            }
        }
        CountDownGroup countDownGroup = new CountDownGroup();
        IntUnaryOperator countDown = countDownGroup::countDown;
        return thrice.applyAsInt(2) + applyTo(thrice::applyAsInt, 3) + countDown.applyAsInt(2);
    }

    static int solvedLocal() {
        List<Integer> doubled = Core.listMapIntToInt(List.<Integer>of(1, 2, 3), n -> n * 2);
        return Core.listGet(doubled, 2);
    }

    static String selfReferring() {
        int step = 2;
        class EvenlyGroup {
            boolean evenly(int n) {
                return n == 0 || (n > 0 && evenly(n - step));
            }
        }
        EvenlyGroup evenlyGroup = new EvenlyGroup();
        IntPredicate evenly = evenlyGroup::evenly;
        class SizesGroup {
            String sizes(int n2) {
                if (n2 <= 0) {
                    return ".";
                } else {
                    return n2 + sizes(n2 - 1);
                }
            }
        }
        SizesGroup sizesGroup = new SizesGroup();
        IntFunction<String> sizes = sizesGroup::sizes;
        class PassedGroup {
            int passed(int x) {
                if (x <= 1) {
                    return x;
                } else {
                    return applyTo(PassedGroup.this::passed, x - 2);
                }
            }
        }
        PassedGroup passedGroup = new PassedGroup();
        IntOp passed = passedGroup::passed;
        return evenly.test(6) + " " + evenly.test(3) + " " + sizes.apply(3) + " " + passed.apply(7);
    }

    static IntCheck checkOf(@Nullable Predicate<Integer> maybe) {
        return maybe == null ? (n -> n > 5) : maybe::test;
    }

    static <T extends @Nullable Object> T same(T x) {
        return x;
    }

    static boolean pickedHere(boolean c) {
        IntCheck held = c ? (n -> n < 0) : (n2 -> n2 > 0);
        return held.apply(-1);
    }

    static int bumpedBy(int n) {
        synchronized (FunctionsGlobal.class) {
            voided = voided + n;
        }
        return n;
    }

    static int flipped(Flip<Integer, String> f) {
        return f.apply("abc");
    }

    static <T extends @Nullable Object> int tagged(Tagged<T> t) {
        return t.apply(1);
    }

    static <T extends Named> String nameWith(Namer<T> n, T x) {
        return n.apply(x) + "/" + x.getName();
    }

    static void specialized() {
        List<Long> longs = List.<Long>of(1L, 2L, 3L);
        List<Double> halves = List.<Double>of(0.5, 1.5);
        List<Integer> counts = List.<Integer>of(3, 1, 2);
        Map<String, Double> byFloat = Core.mapConstructor(List.<Entry<String, Double>>of(new SimpleImmutableEntry<String, Double>("a", 1.5), new SimpleImmutableEntry<String, Double>("b", 2.5)));
        Map<String, Long> byLong = Core.mapConstructor(List.<Entry<String, Long>>of(new SimpleImmutableEntry<String, Long>("a", 1L)));
        Map<Integer, Integer> byInt = Core.mapConstructor(List.<Entry<Integer, Integer>>of(new SimpleImmutableEntry<Integer, Integer>(1, 2)));
        DoubleBinaryOperator addD = (a, x) -> a + x;
        IntBinaryOperator addI = (a2, x2) -> a2 + x2;
        LongBinaryOperator addL = (a3, x3) -> a3 + x3;
        Comparator<Long> downL = (a4, b) -> {
            if (a4 < b) {
                return 1;
            } else if (a4 > b) {
                return -1;
            } else {
                return 0;
            }
        };
        console.log("accumulated " + Core.float64ToString(Core.listedReduceDoubleToDouble(halves, 1.0, addD)) + " " + Core.listedReduceIntToInt(counts, 0, addI) + " " + Long.toString(Core.listedReduceObj(longs, addL::applyAsLong)) + " " + Core.float64ToString(addD.applyAsDouble(1.0, 2.0)) + " " + addI.applyAsInt(1, 2) + " " + Long.toString(addL.applyAsLong(1L, 2L)) + " " + Long.toString(Core.listGet(Core.listSorted(longs, downL::compare), 0)) + " " + downL.compare(1L, 2L));
        class SunkCell {
            @LateInit String value;
        }
        final SunkCell sunk = new SunkCell();
        sunk.value = "";
        DoubleConsumer sinkD = x4 -> {
            sunk.value = sunk.value + " d" + Core.float64ToString(x4);
        };
        IntConsumer sinkI = x5 -> {
            sunk.value = sunk.value + " i" + x5;
        };
        LongConsumer sinkL = x6 -> {
            sunk.value = sunk.value + " l" + Long.toString(x6);
        };
        ObjDoubleConsumer<String> seeD = (k, v) -> {
            sunk.value = sunk.value + " " + k + Core.float64ToString(v);
        };
        ObjIntConsumer<Integer> seeI = (k2, v2) -> {
            sunk.value = sunk.value + " " + k2 + ":" + v2;
        };
        ObjLongConsumer<String> seeL = (k3, v3) -> {
            sunk.value = sunk.value + " " + k3 + Long.toString(v3);
        };
        {
            int length = halves.size();
            int i = 0;
            while (i < length) {
                double item = Core.listGet(halves, i);
                i = i + 1;
                sinkD.accept(item);
            }
        }
        {
            int length = counts.size();
            int i = 0;
            while (i < length) {
                int item = Core.listGet(counts, i);
                i = i + 1;
                sinkI.accept(item);
            }
        }
        {
            int length = longs.size();
            int i = 0;
            while (i < length) {
                long item = Core.listGet(longs, i);
                i = i + 1;
                sinkL.accept(item);
            }
        }
        Core.mappedForEach(byFloat, seeD::accept);
        Core.mappedForEach(byInt, seeI::accept);
        Core.mappedForEach(byLong, seeL::accept);
        sinkD.accept(9.5);
        sinkI.accept(9);
        sinkL.accept(9L);
        seeD.accept("z", 0.5);
        seeI.accept(7, 8);
        seeL.accept("y", 4L);
        console.log("consumed" + sunk.value);
        DoubleBinaryOperator mixD = (k4, v4) -> k4 * v4;
        IntBinaryOperator mixI = (k5, v5) -> k5 + v5;
        LongBinaryOperator mixL = (k6, v6) -> k6 - v6;
        ToDoubleBiFunction<String, Double> toD = (k7, v7) -> v7 * 2.0;
        ToIntBiFunction<String, Long> toI = (k8, v8) -> 7;
        ToLongBiFunction<String, Long> toL = (k9, v9) -> v9 + 1L;
        console.log("entries " + Core.float64ToString(mixD.applyAsDouble(2.0, 1.5)) + " " + mixI.applyAsInt(1, 2) + " " + Long.toString(mixL.applyAsLong(5L, 2L)) + " " + Core.listGet(Core.mappedToListWith(byInt, mixI::applyAsInt), 0) + " " + Core.float64ToString(Core.listGet(Core.mappedToListWith(byFloat, toD::applyAsDouble), 1)) + " " + Core.listGet(Core.mappedToListWith(byLong, toI::applyAsInt), 0) + " " + Long.toString(Core.listGet(Core.mappedToListWith(byLong, toL::applyAsLong), 0)) + " " + Core.float64ToString(toD.applyAsDouble("k", 1.0)) + " " + toI.applyAsInt("k", 1L) + " " + Long.toString(toL.applyAsLong("k", 1L)));
        DoubleUnaryOperator mDD = x7 -> x7 * 2.0;
        DoubleToIntFunction mDI = x8 -> {
            if (Double.compare(x8, 1.0) > 0) {
                return 1;
            } else {
                return 0;
            }
        };
        DoubleToLongFunction mDL = x9 -> 2L;
        IntToDoubleFunction mID = x10 -> (double) x10 * 0.25;
        IntUnaryOperator mII = x11 -> x11 * 10;
        IntToLongFunction mIL = x12 -> (long) x12;
        LongToDoubleFunction mLD = x13 -> 0.25;
        LongToIntFunction mLI = x14 -> 4;
        LongUnaryOperator mLL = x15 -> x15 * 3L;
        DoubleFunction<String> mDO = x16 -> "d" + Core.float64ToString(x16);
        IntFunction<String> mIO = x17 -> "i" + x17;
        LongFunction<String> mLO = x18 -> "l" + Long.toString(x18);
        ToDoubleFunction<String> mOD = s -> 1.0;
        ToIntFunction<String> mOI = s2 -> 5;
        ToLongFunction<String> mOL = s3 -> 9L;
        console.log("mapped " + Core.float64ToString(Core.listGet(Core.listMapDoubleToDouble(halves, mDD), 1)) + " " + Core.listGet(Core.listMapDoubleToInt(halves, mDI), 1) + " " + Long.toString(Core.listGet(Core.listMapDoubleToObj(halves, mDL::applyAsLong), 0)) + " " + Core.float64ToString(Core.listGet(Core.listMapIntToDouble(counts, mID), 0)) + " " + Core.listGet(Core.listMapIntToInt(counts, mII), 1) + " " + Long.toString(Core.listGet(Core.listMapIntToObj(counts, mIL::applyAsLong), 2)) + " " + Core.float64ToString(Core.listGet(Core.listMapObjToDouble(longs, mLD::applyAsDouble), 0)) + " " + Core.listGet(Core.listMapObjToInt(longs, mLI::applyAsInt), 0) + " " + Long.toString(Core.listGet(Core.listMapObjToObj(longs, mLL::applyAsLong), 2)));
        console.log("mapped " + Core.listGet(Core.listMapDoubleToObj(halves, mDO), 0) + " " + Core.listGet(Core.listMapIntToObj(counts, mIO), 0) + " " + Core.listGet(Core.listMapObjToObj(longs, mLO::apply), 0) + " " + Core.float64ToString(Core.listGet(Core.listMapObjToDouble(List.<String>of("s"), mOD), 0)) + " " + Core.listGet(Core.listMapObjToInt(List.<String>of("s"), mOI), 0) + " " + Long.toString(Core.listGet(Core.listMapObjToObj(List.<String>of("s"), mOL::applyAsLong), 0)));
        console.log("mapped " + Core.float64ToString(mDD.applyAsDouble(1.0)) + " " + mDI.applyAsInt(0.5) + " " + Long.toString(mDL.applyAsLong(0.5)) + " " + Core.float64ToString(mID.applyAsDouble(2)) + " " + mII.applyAsInt(2) + " " + Long.toString(mIL.applyAsLong(2)) + " " + Core.float64ToString(mLD.applyAsDouble(1L)) + " " + mLI.applyAsInt(1L) + " " + Long.toString(mLL.applyAsLong(2L)) + " " + mDO.apply(1.5) + " " + mIO.apply(2) + " " + mLO.apply(3L) + " " + Core.float64ToString(mOD.applyAsDouble("s")) + " " + mOI.applyAsInt("s") + " " + Long.toString(mOL.applyAsLong("s")));
        DoublePredicate pD = x19 -> Double.compare(x19, 1.0) < 0;
        IntPredicate pI = x20 -> x20 > 1;
        LongPredicate pL = n -> n > 1L;
        BooleanSupplier sB = () -> true;
        DoubleSupplier sD = () -> 0.5;
        IntSupplier sI = () -> 3;
        LongSupplier sL = () -> 7L;
        @Nullable Predicate<Long> maybeL = pL::test;
        @Nullable Predicate<Long> noL = null;
        console.log("tested " + Core.listFilterDouble(halves, pD).size() + " " + Core.listFilterInt(counts, pI).size() + " " + Core.listFilterObj(longs, pL::test).size() + " " + pD.test(0.5) + " " + pI.test(1) + " " + pL.test(2L) + " " + sB.getAsBoolean() + " " + Core.float64ToString(sD.getAsDouble()) + " " + sI.getAsInt() + " " + Long.toString(sL.getAsLong()) + " " + Core.listFilterObj(longs, maybeL == null ? (n2 -> true) : maybeL::test).size() + " " + Core.listFilterObj(longs, noL == null ? (n3 -> true) : noL::test).size());
    }

    static {
        console = Core.getConsole(Logger.getLogger("functions"));
        Counter counter = makeCounter(10);
        counter.apply();
        console.log("count " + counter.apply());
        Counter other = makeCounter(0);
        console.log("other " + other.apply() + " count " + counter.apply());
        IntOp addTwo = twice(FunctionsGlobal::addOne);
        console.log("twice " + addTwo.apply(5) + " " + applyTo(FunctionsGlobal::addOne, 1));
        console.log("triple " + applyTo(Scaler::triple, 4) + " " + twice(Scaler::triple).apply(2));
        ns = List.<Integer>of(5, 2, 8, 1, 4);
        List<Integer> doubled = Core.listMapIntToInt(ns, n -> n * 2);
        List<Integer> big = Core.listFilterInt(doubled, n -> n > 4);
        console.log(Core.listJoinInt(big, ", ", n -> Integer.toString(n)));
        List<Integer> order = Core.listSortedInt(ns, (a, b) -> a - b);
        console.log(Core.listJoinInt(order, " ", n -> Integer.toString(n)));
        int total = 0;
        {
            int length = ns.size();
            int i2 = 0;
            while (i2 < length) {
                int n = Core.listGet(ns, i2);
                i2 = i2 + 1;
                total = total + n;
            }
        }
        console.log("total " + total);
        Button button = new Button("hits", makeCounter(0));
        button.press();
        console.log(button.press());
        List<Counter> makers = new ArrayList<>();
        {
            int i = 0;
            while (i < 3) {
                int k = i * 10;
                makers.add(() -> k);
                i = i + 1;
            }
        }
        console.log(Core.listJoinObj(makers, " ", c -> Integer.toString(c.apply())));
        Supplier<Generator<Optional<? super Object>>> fn8 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class FsCell {
                @LateInit List<Counter> value;
            }
            final FsCell fs = new FsCell();
            class ICell {
                int value;
            }
            final ICell i = new ICell();
            i.value = 0;
            class JCell {
                int value;
            }
            final JCell j = new JCell();
            j.value = 0;
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            fs.value = new ArrayList<>();
                            i.value = 0;
                            caseIndex.value = 1;
                            break;
                        case 1:
                            if (i.value < 3) {
                                caseIndex.value = 2;
                            } else {
                                caseIndex.value = 3;
                            }
                            break;
                        case 2: {
                            j.value = i.value * 10;
                            List<Counter> t = fs.value;
                            Counter t2;
                            {
                                int j2 = j.value;
                                t2 = () -> j2;
                            }
                            t.add(t2);
                            caseIndex.value = 4;
                            return new ValueResult<>(Optional.empty());
                        }
                        case 3:
                            console.log(Core.listJoinObj(fs.value, " ", c -> Integer.toString(c.apply())));
                            caseIndex.value = -1;
                            return new ValueResult<>(Optional.empty());
                        case 4: {
                            List<Counter> t3 = fs.value;
                            Counter t4;
                            {
                                int j2 = j.value;
                                t4 = () -> j2 + 1;
                            }
                            t3.add(t4);
                            i.value = i.value + 1;
                            caseIndex.value = 1;
                            break;
                        }
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        drive(5, fn8);
        console.log("sum " + sumFrom(ns, 4) + " doubles " + doubles("bookkeeper"));
        console.log("climb " + climb(0) + " " + climb(1));
        IntOp even = parity(10);
        Counter esc = escaping(4);
        esc.apply();
        Counter step = new Countdown(9).stepper();
        step.apply();
        console.log("escaped " + even.apply(4) + " " + even.apply(3) + " " + esc.apply() + " " + step.apply());
        Gate gate = new Gate();
        console.log("gate " + gate.allows(0) + " " + gate.passed(4));
        gate.check = x -> x - 1;
        console.log("gate " + gate.allows(1) + " " + gate.allows(2) + " " + gate.passed(4));
        @Nullable Integer none = gate.allows(0) ? Integer.valueOf(3) : null;
        console.log(stringIsPalindrome("step on no pets") + " " + stringIsPalindrome("steps"));
        console.log(intOrZero(none) + " " + listFirstOr(List.<Integer>of(4, 5), 0) + " " + listFirstOr(List.<String>of("x"), "-"));
        console.log(stringPadded("ab", 2) + " " + stringPadded("ab", 1, "*"));
        console.log(gate.passed(4) + " " + gatePassed(gate, "gate"));
        List<String> tags = Core.listMapIntToObj(ns, n -> "<" + n + ">");
        String digits = Core.listedReduceIntToObj(ns, "", (s, n) -> s + n);
        named = Core.mapConstructor(List.<Entry<String, Integer>>of(new SimpleImmutableEntry<String, Integer>("a", 1), new SimpleImmutableEntry<String, Integer>("b", 2)));
        List<String> entries = Core.mappedToListWith(named, (k, v) -> k + "=" + v);
        console.log(Core.listGet(tags, 0) + Core.listGet(tags, 4) + " " + digits + " " + Core.listJoinObj(entries, ",", e -> e));
        String hashed = listFirstThrough(List.<Integer>of(3), n -> "#" + n);
        int bumped = listFirstThrough(List.<Integer>of(3), n -> n + 1);
        console.log(hashed + " " + bumped + " " + listFirstOr(List.<Integer>of(4, 5), 0));
        Step viaStep = addTwo::apply;
        IntOp backToOp = viaStep::apply;
        Step stepRef = FunctionsGlobal::addOne;
        Mapping<Integer, Integer> mapping = stepRef::apply;
        Mapping<Integer, Integer> explicit = viaStep::apply;
        console.log("converted " + viaStep.apply(1) + " " + backToOp.apply(2) + " " + applyTo(stepRef::apply, 4) + " " + mapping.apply(5) + " " + explicit.apply(6));
        List<Integer> odd = kept(ns, n -> n % 2 == 1);
        List<Integer> down = ordered(ns, (a, b) -> b - a);
        int sum = summed(ns, (a, n) -> a + n);
        List<String> pairs = shown(named, (k, v) -> k + v);
        Comparator<Integer> reversed = FunctionsGlobal::backwards;
        IntOrder viaOrder = reversed::compare;
        List<Integer> back = ordered(ns, viaOrder::apply);
        IntOp widened = x -> orZero(x);
        MaybeInt maybeRef = n -> addOne(n);
        IntOp f = widened;
        MaybeInt maybeVal = n -> f.apply(n);
        seen = "";
        ObjIntConsumer<String> fn23 = (k, v) -> {
            seen = seen + k;
        };
        visited(named, fn23);
        console.log("roles " + Core.listJoinInt(odd, ",", n -> Integer.toString(n)) + " " + Core.listGet(down, 0) + " " + sum + " " + Core.listJoinObj(pairs, ",", e -> e) + " " + seen + " " + viaOrder.apply(1, 2) + " " + Core.listGet(back, 0));
        console.log("adapted " + orZero(4) + " " + orLess(maybeRef, 1) + " " + orLess(maybeVal, 2));
        primitiveRoles();
        Pred positive = x -> x > 0;
        IntOp doubler = x -> x * 2;
        consumed = 0;
        IntConsumer fn28 = n -> {
            consumed = consumed + n;
        };
        IntConsumer consume = fn28;
        @Nullable IntOp maybeDouble = positive.apply(1) ? doubler : null;
        if (maybeDouble != null) {
            console.log("module " + positive.apply(2) + " " + doubler.apply(3) + " " + maybeDouble.apply(4) + " " + maybeDouble.apply(5));
        }
        consume.accept(1);
        consume.accept(2);
        IntFunction<String> shownAs = n -> "n" + n;
        IntUnaryOperator plusOne = FunctionsGlobal::addOne;
        Comparator<Integer> cmp = (a, b) -> a - b;
        console.log("applied " + positive.apply(-1) + " " + doubler.apply(6) + " " + consumed + " " + shownAs.apply(7) + " " + applied(plusOne::applyAsInt, 8) + " " + plusOne.applyAsInt(9) + " " + cmp.compare(1, 2) + " " + tinyOrNot(x -> Double.compare(x, 1.0) < 0));
        tallyNow = new Tally(1);
        Tally receiver = tallyNow;
        Counter boundEarly = () -> receiver.get();
        tallies = 0;
        Tally receiver2 = nextTally();
        Counter fromNext = () -> receiver2.get();
        retally();
        console.log("bound " + boundEarly.apply() + " " + tallyNow.get() + " " + boundLocal() + " " + tallies + " " + fromNext.apply() + " " + fromNext.apply() + " " + tallies);
        int earlyFactorial = factorialOf(5);
        console.log("declared " + earlyFactorial + " " + halfOf(9) + " " + applyTo(FunctionsGlobal::halfOf, 7) + " " + twice(FunctionsGlobal::factorialOf).apply(3) + " " + untypedLocal());
        List<String> solvedShown = Core.listMapIntToObj(List.<Integer>of(1, 22), n -> Integer.toString(n));
        List<String> marked = Core.listMapIntToObj(List.<Integer>of(3, 4), x -> x + "!");
        console.log("solved " + Core.listGet(solvedShown, 1) + " " + solvedLocal() + " " + Core.listGet(marked, 0));
        selfCalled = n -> n <= 0 || !FunctionsGlobal.selfCalled.test(n - 1);
        oddAtTop = n -> n != 0 && FunctionsGlobal.evenAtTop.test(n - 1);
        evenAtTop = n -> n == 0 || oddAtTop.test(n - 1);
        console.log("itself " + selfCalled.test(4) + " " + selfCalled.test(3) + " " + evenAtTop.test(4) + " " + oddAtTop.test(3) + " " + selfReferring());
        IntCheck picked = checkOf(null).apply(6) ? (n -> n < 0) : (n -> n > 0);
        IntOp sameLiteral = same(x -> x + 2);
        IntOp sameRef = same(FunctionsGlobal::addOne);
        console.log("branches " + checkOf(null).apply(6) + " " + checkOf(selfCalled::test).apply(3) + " " + picked.apply(-1) + " " + sameLiteral.apply(1) + " " + sameRef.apply(1) + " " + pickedHere(false));
        Climber climber = new Climber(3);
        console.log("this " + climber.evens() + " " + climber.odds(1) + " " + climber.ping(3));
        voided = 0;
        IntConsumer fn42 = n -> {
            voided = voided + n;
        };
        IntConsumer pureLast = fn42;
        Consumer<String> fn43 = s -> {
        };
        Consumer<String> compared = fn43;
        ObjIntConsumer<String> fn44 = (k, v) -> {
        };
        ObjIntConsumer<String> emptyKey = fn44;
        IntConsumer calledLast = n -> bumpedBy(n);
        IntConsumer fn46 = n -> {
            if (n > 0) {
                bumpedBy(n);
            }
        };
        IntConsumer shortCut = fn46;
        IntConsumer fn47 = n -> {
            if (n > 0) {
                bumpedBy(n);
            }
        };
        IntConsumer branchedLast = fn47;
        pureLast.accept(1);
        compared.accept("x");
        emptyKey.accept("", 1);
        calledLast.accept(10);
        shortCut.accept(-1);
        shortCut.accept(100);
        branchedLast.accept(1000);
        {
            List<Integer> list = List.<Integer>of(1, 2);
            int length2 = list.size();
            int i3 = 0;
            while (i3 < length2) {
                int n2 = Core.listGet(list, i3);
                i3 = i3 + 1;
            }
        }
        {
            List<Integer> list2 = List.<Integer>of(20000, 0);
            int length3 = list2.size();
            int i4 = 0;
            while (i4 < length3) {
                int n3 = Core.listGet(list2, i4);
                i4 = i4 + 1;
                bumpedBy(n3);
            }
        }
        console.log("voided " + voided);
        Object anyPositive = positive;
        List<Object> mixed = List.<Object>of(positive, 1, "two", doubler);
        Map<String, Object> anyMap = Core.mapConstructor(List.<Entry<String, Object>>of(new SimpleImmutableEntry<String, Object>("p", anyPositive)));
        @Nullable Object maybeAny = maybeDouble;
        @Nullable Integer maybeInt = positive.apply(2) ? Integer.valueOf(3) : null;
        @Nullable Object maybeAnyInt = maybeInt;
        console.log("any " + mixed.size() + " " + anyMap.size() + " " + (maybeAny != null) + " " + (maybeAnyInt != null));
        Flip<Integer, String> fn48 = s -> {
            if (s.equals("abc")) {
                return 3;
            } else {
                return 0;
            }
        };
        Flip<Integer, String> flip = fn48;
        Tagged<Boolean> tag = x -> x + 1;
        Namer<Dog> namer = d -> "<" + d.name + ">";
        Flip<String, Integer> shownInt = i -> Integer.toString(i);
        console.log("shapes " + flipped(flip) + " " + tagged(tag) + " " + tagged(x -> x * 5) + " " + new TagBox().run(tag) + " " + nameWith(namer, new Dog("rex")) + " " + shownInt.apply(5));
        specialized();
    }
}
