package nullable_generics;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.Objects;
import java.util.function.BiConsumer;
import java.util.function.Function;
import java.util.function.IntFunction;
import java.util.function.Predicate;
import java.util.function.ToIntFunction;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class NullableGenericsGlobal {
    private NullableGenericsGlobal() {}

    public static <T> @Nullable T firstOrNull(List<T> ls) {
        if (ls.isEmpty()) {
            return null;
        } else {
            return Core.listGet(ls, 0);
        }
    }

    public static <T> T withDefault(T x, @Nullable T y) {
        T y2 = y != null ? y : x;
        return y2;
    }

    public static <T> T withDefault(T x) {
        return NullableGenericsGlobal.<T>withDefault(x, null);
    }

    static <A extends @Nullable Object, B extends Named> Entry<A, @Nullable B> halfNamed(A a) {
        return new SimpleImmutableEntry<A, @Nullable B>(a, null);
    }

    static <T> T known(@Nullable T x) {
        return Objects.requireNonNull(x);
    }

    static @Nullable Integer positive(int n) {
        if (n > 0) {
            return n;
        } else {
            return null;
        }
    }

    public static <T> T pick(T x, List<@Nullable T> ls) {
        {
            @Nullable T subject = Core.listGet(ls, 0);
            if (subject == null) {
                return x;
            } else {
                return subject;
            }
        }
    }

    public static <T> T tryMap(T x, Function<T, @Nullable T> f) {
        {
            @Nullable T subject = f.apply(x);
            if (subject == null) {
                return x;
            } else {
                return subject;
            }
        }
    }

    public static <TA extends @Nullable Object, TB> Entry<TA, @Nullable TB> pairUp(TA a, TB b) {
        return new SimpleImmutableEntry<TA, @Nullable TB>(a, b);
    }

    public static <T> List<T> compact(List<@Nullable T> ls) {
        List<T> b = new ArrayList<>();
        {
            int length = ls.size();
            int i = 0;
            while (i < length) {
                @Nullable T x = Core.listGet(ls, i);
                i = i + 1;
                if (x != null) {
                    b.add(x);
                }
            }
        }
        return Core.listCopyOf(b);
    }

    public static void fill(List<@Nullable Integer> b) {
        b.add(null);
        b.add(7);
    }

    public static int total(Map<String, @Nullable Integer> m) {
        class NCell {
            int value;
        }
        final NCell n = new NCell();
        n.value = 0;
        BiConsumer<String, @Nullable Integer> fn = (k, v) -> {
            if (v != null) {
                n.value = n.value + v;
            }
        };
        Core.mappedForEach(m, fn);
        return n.value;
    }

    static <W> int size(Box<W> b) {
        return b.all().size();
    }

    static <W> W relay(W w) {
        return pick(w, Core.<@Nullable W>listOf((W) null));
    }

    static @Nullable Integer halve(int i) {
        if (i % 2 == 0) {
            return i / 2;
        } else {
            return null;
        }
    }

    static @Nullable String dropS(String s) {
        if (s.equals("s")) {
            return null;
        } else {
            return s;
        }
    }

    public static <T> int present(Pile<T> p) {
        return compact(p.all()).size();
    }

    static int take(Holder<@Nullable Integer> h) {
        {
            @Nullable Integer subject = h.get();
            if (subject == null) {
                return 0;
            } else {
                return subject;
            }
        }
    }

    static Holder<@Nullable Integer> mk() {
        return new Held<Integer>(3);
    }

    static <W> Holder<@Nullable W> up(Held<W> b) {
        return b;
    }

    static String shown(Holder<@Nullable Integer> h) {
        @Nullable Integer subject = h.get();
        return Integer.toString(subject == null ? -1 : subject);
    }

    public static int applyOr(int x, IntMaybe f) {
        {
            @Nullable Integer subject = f.apply(x);
            if (subject == null) {
                return -1;
            } else {
                return subject;
            }
        }
    }

    public static int mapIntOr(int x, IntFunction<@Nullable Integer> f) {
        {
            @Nullable Integer subject = f.apply(x);
            if (subject == null) {
                return -1;
            } else {
                return subject;
            }
        }
    }

    public static <T> Function<T, @Nullable T> maker(T x, boolean keep) {
        if (keep) {
            return y -> x;
        } else {
            return y -> null;
        }
    }

    public static int applyAll(int x, List<IntMaybe> fs) {
        int sum = 0;
        {
            int length = fs.size();
            int i = 0;
            while (i < length) {
                IntMaybe f = Core.listGet(fs, i);
                i = i + 1;
                int t = sum;
                @Nullable Integer subject = f.apply(x);
                sum = t + (subject == null ? -1 : subject);
            }
        }
        return sum;
    }

    public static <T> int applyMixed(@Nullable T x, List<Mixed<T>> fs) {
        int sum = 0;
        {
            int length = fs.size();
            int i = 0;
            while (i < length) {
                Mixed<T> f = Core.listGet(fs, i);
                i = i + 1;
                int t = sum;
                @Nullable Integer subject = f.apply(x);
                sum = t + (subject == null ? -1 : subject);
            }
        }
        return sum;
    }

    static @Nullable Integer halveOr(int i) {
        if (i % 2 == 0) {
            return i / 2;
        } else {
            return null;
        }
    }

    static @Nullable Integer sized(@Nullable String s) {
        if (s == null) {
            return null;
        } else {
            return 1;
        }
    }

    static <U> @Nullable U firstOf(List<@Nullable U> ls) {
        return Core.listGet(ls, 0);
    }

    static <U> U same(U x) {
        return x;
    }

    static <U> int callWith(ToIntFunction<@Nullable U> f, @Nullable U x) {
        return f.applyAsInt(x);
    }

    public static @Nullable IntMaybe makeMaybe(int i) {
        if (i > 0) {
            return NullableGenericsGlobal::halveOr;
        } else {
            return null;
        }
    }

    static @Nullable Integer onMaybeOr(@Nullable IntMaybe f) {
        if (f != null) {
            return f.apply(10);
        } else {
            return null;
        }
    }

    public static int callOr(@Nullable IntMaybe f, int x) {
        if (f == null) {
            return -2;
        }
        {
            @Nullable Integer subject = f.apply(x);
            if (subject == null) {
                return -1;
            } else {
                return subject;
            }
        }
    }

    static int makeOr(@Nullable MaybeMaker f, int i, int x) {
        if (f != null) {
            return callOr(f.apply(i), x);
        } else {
            return -3;
        }
    }

    static int onOr(@Nullable OnMaybeOr f, @Nullable IntMaybe g) {
        if (f == null) {
            return -4;
        }
        {
            @Nullable Integer subject = f.apply(g);
            if (subject == null) {
                return -1;
            } else {
                return subject;
            }
        }
    }

    static int callSix(@Nullable IntMaybe g) {
        return callOr(g, 6);
    }

    static int makeFour(@Nullable MaybeMaker g) {
        return makeOr(g, 1, 4);
    }

    static int mapOr(@Nullable Make<@Nullable Integer> f, int x) {
        if (f == null) {
            return -2;
        }
        {
            @Nullable Integer subject = f.apply(x);
            if (subject == null) {
                return -1;
            } else {
                return subject;
            }
        }
    }

    static @Nullable Make<@Nullable Integer> makeMapper(int i) {
        if (i > 0) {
            return NullableGenericsGlobal::halveOr;
        } else {
            return null;
        }
    }

    static int makeMapOr(@Nullable Make<@Nullable Make<@Nullable Integer>> f, int i, int x) {
        if (f != null) {
            return mapOr(f.apply(i), x);
        } else {
            return -3;
        }
    }

    static @Nullable Integer onMapper(@Nullable Make<@Nullable Integer> f) {
        if (f != null) {
            return f.apply(10);
        } else {
            return null;
        }
    }

    static int onMapOr(@Nullable OnOr<@Nullable Make<@Nullable Integer>> f, @Nullable Make<@Nullable Integer> g) {
        if (f == null) {
            return -4;
        }
        {
            @Nullable Integer subject = f.apply(g);
            if (subject == null) {
                return -1;
            } else {
                return subject;
            }
        }
    }

    static int mapSix(@Nullable Make<@Nullable Integer> g) {
        return mapOr(g, 6);
    }

    public static <V> @Nullable V eitherOr(@Nullable V a, @Nullable V b) {
        if (a != null) {
            return a;
        } else {
            return b;
        }
    }

    static @Nullable String heldNow(Cell<String> c) {
        return c.held;
    }

    public static boolean firstIsNull(List<Integer> ls) {
        return Core.listGet(ls, 0) == null;
    }

    static <T extends @Nullable Object> boolean someOf(List<T> ls, Predicate<T> p) {
        {
            int i = 0;
            while (i < ls.size()) {
                if (p.test(Core.listGet(ls, i))) {
                    return true;
                }
                i = i + 1;
            }
        }
        return false;
    }

    public static boolean anyNull(List<Integer> ls) {
        return someOf(ls, x -> x == null);
    }

    public static int countNulls(List<Integer> ls) {
        return Core.listFilterInt(ls, x -> false).size();
    }

    public static boolean madeNull(Making<Integer> m) {
        return m.apply() == null;
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("nullable_generics"));
        List<String> strings = List.<String>of("a", "b");
        List<String> noStrings = List.<String>of();
        List<Integer> ints = List.<Integer>of(1, 2);
        @Nullable String a = firstOrNull(strings);
        @Nullable String b = firstOrNull(noStrings);
        @Nullable Integer c = firstOrNull(ints);
        console.log((a == null) + " " + (b == null) + " " + (c == null));
        @Nullable String subject = firstOrNull(List.<String>of("x"));
        console.log(subject == null ? "none" : subject);
        @Nullable Integer subject2 = firstOrNull(Core.listSlice(ints, 1, 2));
        String t = (subject2 == null ? -1 : subject2) + " ";
        @Nullable Integer subject3 = firstOrNull(List.<Integer>of(3));
        console.log(t + (subject3 == null ? -1 : subject3));
        Slot<String> slot = new Slot<String>("s");
        console.log((slot.kept(true) == null) + " " + (slot.kept(false) == null));
        @Nullable String subject4 = new Slot<String>("s").kept(true);
        console.log(subject4 == null ? "none" : subject4);
        List<Named> nameds = List.<Named>of(new Named("m"));
        List<Named> noNameds = List.<Named>of();
        @Nullable Named n = firstOrNull(List.<Named>of(new Named("n")));
        String t2 = (firstOrNull(nameds) == null) + " " + (firstOrNull(noNameds) == null) + " ";
        @Nullable String subject5 = n == null ? null : n.name;
        console.log(t2 + (subject5 == null ? "none" : subject5));
        @Nullable Named subject7 = firstOrNull(noNameds);
        @Nullable String subject6 = subject7 == null ? null : subject7.name;
        console.log(subject6 == null ? "none" : subject6);
        console.log(withDefault("a", "b"));
        console.log(withDefault("a"));
        console.log(withDefault(1) + " " + withDefault("c") + " " + withDefault(4, 5));
        Entry<Integer, @Nullable Named> halfThree = NullableGenericsGlobal.<Integer, Named>halfNamed(3);
        Entry<Integer, @Nullable Named> halfMade = NullableGenericsGlobal.<Integer, Named>halfNamed(9);
        console.log(halfThree.getKey() + " " + (halfThree.getValue() == null) + " " + (halfMade.getValue() == null));
        Named got;
        try {
            got = NullableGenericsGlobal.<Named>known(halfThree.getValue());
        } catch (RuntimeException ignored) {
            got = new Named("bubbled");
        }
        int minus;
        try {
            minus = NullableGenericsGlobal.<Integer>known(positive(0));
        } catch (RuntimeException ignored2) {
            minus = -1;
        }
        console.log(known(new Named("n")).name + " " + got.name + " " + known(2) + " " + minus);
        List<@Nullable Integer> someInts = Core.<@Nullable Integer>listOf(null, 2);
        List<@Nullable String> someStrs = Core.<@Nullable String>listOf("a", null);
        console.log(pick(1, someInts) + " " + pick("b", someStrs) + " " + relay(6) + " " + relay("r"));
        console.log(tryMap(8, NullableGenericsGlobal::halve) + " " + tryMap(3, NullableGenericsGlobal::halve) + " " + tryMap("s", NullableGenericsGlobal::dropS) + " " + tryMap("t", s -> s + "!"));
        Box<Integer> box = new Box<Integer>(4);
        List<@Nullable Integer> all = box.all();
        String t3 = all.size() + " ";
        @Nullable Integer subject8 = Core.listGet(all, 0);
        String t4 = t3 + (subject8 == null ? -1 : subject8) + " ";
        @Nullable Integer subject9 = Core.listGet(all, 1);
        console.log(t4 + (subject9 == null ? -1 : subject9) + " " + size(new Box<String>("s")) + " " + size(box));
        Entry<Integer, @Nullable String> pair = pairUp(1, "x");
        String t5 = pair.getKey() + " ";
        @Nullable String subject10 = pair.getValue();
        String t6 = t5 + (subject10 == null ? "none" : subject10) + " ";
        @Nullable Integer subject11 = pairUp("k", 2).getValue();
        console.log(t6 + (subject11 == null ? -1 : subject11));
        List<@Nullable Integer> built = new ArrayList<>();
        built.add(1);
        fill(built);
        Map<String, @Nullable Integer> counts = Core.mapConstructor(List.<Entry<String, @Nullable Integer>>of(new SimpleImmutableEntry<String, @Nullable Integer>("a", null), new SimpleImmutableEntry<String, @Nullable Integer>("b", 3)));
        @Nullable Integer subject12 = Core.listGet(built, 1);
        int second = subject12 == null ? -1 : subject12;
        @Nullable Integer subject13 = Core.listGet(built, 2);
        int third = subject13 == null ? -1 : subject13;
        @Nullable Integer subject14 = counts.getOrDefault("a", -1);
        int gotA = subject14 == null ? -2 : subject14;
        console.log(compact(someInts).size() + " " + Core.listGet(compact(someStrs), 0) + " " + built.size() + " " + second + " " + third + " " + compact(Core.listCopyOf(built)).size() + " " + total(counts) + " " + gotA);
        Holder<@Nullable Integer> held = new Held<Integer>(1);
        List<Holder<@Nullable Integer>> holders = List.<Holder<@Nullable Integer>>of(new Held<Integer>(4), new IntBox(5), new Empty<Integer>(), new Deep<Integer>(6));
        Mid<@Nullable Integer> mid = new Deep<Integer>(7);
        Holder<@Nullable Integer> deep = new Deep<Integer>(8);
        Holder<@Nullable Integer> nine = new Held<Integer>(9);
        @Nullable Integer subject15 = held.get();
        int fromHeld = subject15 == null ? 0 : subject15;
        @Nullable Integer subject16 = mk().get();
        int fromMk = subject16 == null ? 0 : subject16;
        @Nullable Integer subject17 = mid.get();
        int fromMid = subject17 == null ? 0 : subject17;
        @Nullable Integer subject18 = deep.get();
        int fromDeep = subject18 == null ? 0 : subject18;
        console.log(fromHeld + " " + take(new Held<Integer>(2)) + " " + fromMk + " " + Core.listJoinObj(holders, ",", NullableGenericsGlobal::shown) + " " + fromMid + " " + fromDeep + " " + nine.name());
        Holder<@Nullable Named> shelved = new Shelf<Named>(new Named("sh"));
        Holder<@Nullable String> upped = up(new Held<String>("w"));
        Valued<@Nullable Integer> valued = new IntCell(null);
        IntSink sink = new IntSink();
        Sink<@Nullable Integer> asSink = sink;
        asSink.put(null);
        boolean wasNull = sink.last == null;
        asSink.put(5);
        Pile<Integer> stack = new Labeled<Integer>(1, 2);
        @Nullable Named subject20 = shelved.get();
        @Nullable String subject19 = subject20 == null ? null : subject20.name;
        String shelf = subject19 == null ? "none" : subject19;
        @Nullable String subject21 = upped.get();
        String uppedOr = subject21 == null ? "none" : subject21;
        @Nullable Integer subject22 = valued.getValue();
        int valuedOr = subject22 == null ? -1 : subject22;
        @Nullable Integer subject23 = sink.last;
        int lastOr = subject23 == null ? -1 : subject23;
        @Nullable Integer subject24 = Core.listGet(stack.all(), 0);
        int top = subject24 == null ? -1 : subject24;
        @Nullable Integer subject25 = Core.listGet(stack.all(), 1);
        int below = subject25 == null ? -1 : subject25;
        console.log(shelf + " " + uppedOr + " " + valuedOr + " " + wasNull + " " + lastOr);
        console.log(top + " " + below + " " + present(stack));
        IntFunction<@Nullable Integer> keeps = NullableGenericsGlobal.<Integer>maker(5, true)::apply;
        IntFunction<@Nullable Integer> drops = NullableGenericsGlobal.<Integer>maker(5, false)::apply;
        IntFunction<@Nullable Integer> holdsF = new Holds<Integer>(NullableGenericsGlobal::halveOr).f::apply;
        List<IntMaybe> maybes = List.<IntMaybe>of(NullableGenericsGlobal::halveOr, keeps::apply);
        IntMaybe firstMaybe = Core.listGet(maybes, 0);
        IntMaybe secondMaybe = Core.listGet(maybes, 1);
        OnMaybe onMaybe = f -> f.apply(4);
        @Nullable Integer subject26 = holdsF.apply(6);
        int fromHeld6 = subject26 == null ? -1 : subject26;
        @Nullable Integer subject27 = holdsF.apply(7);
        int fromHeld7 = subject27 == null ? -1 : subject27;
        @Nullable Integer subject28 = firstMaybe.apply(3);
        int fromFirst = subject28 == null ? -1 : subject28;
        @Nullable Integer subject29 = secondMaybe.apply(0);
        int fromSecond = subject29 == null ? -1 : subject29;
        @Nullable Integer subject30 = onMaybe.apply(NullableGenericsGlobal::halveOr);
        int fromOn = subject30 == null ? -1 : subject30;
        int applied = applyOr(3, NullableGenericsGlobal::halveOr);
        console.log(applyOr(1, keeps::apply) + " " + applyOr(1, drops::apply) + " " + fromHeld6 + " " + fromHeld7);
        console.log(fromFirst + " " + fromSecond + " " + fromOn + " " + applied + " " + mapIntOr(6, NullableGenericsGlobal::halveOr) + " " + mapIntOr(5, NullableGenericsGlobal::halveOr));
        List<Mixed<String>> mixeds = List.<Mixed<String>>of(NullableGenericsGlobal::sized, s -> null);
        Mixed<String> firstMixed = Core.listGet(mixeds, 0);
        String t7 = applyAll(4, maybes) + " " + applyAll(3, maybes) + " " + applyMixed("a", mixeds) + " " + NullableGenericsGlobal.<String>applyMixed(null, mixeds) + " ";
        @Nullable Integer subject31 = firstMixed.apply("b");
        console.log(t7 + (subject31 == null ? -1 : subject31));
        @Nullable IntMaybe m2 = firstOf(Core.<@Nullable IntMaybe>listOf(NullableGenericsGlobal::halveOr, null));
        @Nullable IntMaybe m2none = firstOf(Core.<@Nullable IntMaybe>listOf(null, NullableGenericsGlobal::halveOr));
        console.log(callOr(m2, 8) + " " + callOr(m2, 5) + " " + callOr(m2none, 8));
        MaybeMaker m3 = NullableGenericsGlobal.<MaybeMaker>same(NullableGenericsGlobal::makeMaybe);
        Pod<MaybeMaker> cell = new Pod<MaybeMaker>(NullableGenericsGlobal::makeMaybe, null);
        MaybeMaker fromCell = cell.item;
        @Nullable MaybeMaker spare = cell.spare;
        console.log(callOr(m3.apply(1), 6) + " " + callOr(m3.apply(1), 5) + " " + callOr(m3.apply(0), 6) + " " + makeOr(fromCell, 1, 4) + " " + makeOr(spare, 1, 4));
        @Nullable MaybeMaker m4 = firstOf(Core.<@Nullable MaybeMaker>listOf(NullableGenericsGlobal::makeMaybe, null));
        @Nullable MaybeMaker m4none = firstOf(Core.<@Nullable MaybeMaker>listOf((MaybeMaker) null));
        console.log(makeOr(m4, 1, 2) + " " + makeOr(m4, 1, 3) + " " + makeOr(m4, 0, 2) + " " + makeOr(m4none, 1, 2));
        OnMaybeOr p3 = NullableGenericsGlobal.<OnMaybeOr>same(NullableGenericsGlobal::onMaybeOr);
        @Nullable OnMaybeOr p4 = firstOf(Core.<@Nullable OnMaybeOr>listOf(NullableGenericsGlobal::onMaybeOr));
        @Nullable Integer subject32 = p3.apply(NullableGenericsGlobal::halveOr);
        String t8 = (subject32 == null ? -1 : subject32) + " ";
        @Nullable Integer subject33 = p3.apply(null);
        console.log(t8 + (subject33 == null ? -1 : subject33) + " " + onOr(p4, NullableGenericsGlobal::halveOr) + " " + onOr(p4, null) + " " + onOr(firstOf(Core.<@Nullable OnMaybeOr>listOf((OnMaybeOr) null)), NullableGenericsGlobal::halveOr));
        int w2 = NullableGenericsGlobal.<IntMaybe>callWith(NullableGenericsGlobal::callSix, NullableGenericsGlobal::halveOr);
        int w2none = NullableGenericsGlobal.<IntMaybe>callWith(NullableGenericsGlobal::callSix, null);
        int w4 = NullableGenericsGlobal.<MaybeMaker>callWith(NullableGenericsGlobal::makeFour, NullableGenericsGlobal::makeMaybe);
        int w4none = NullableGenericsGlobal.<MaybeMaker>callWith(NullableGenericsGlobal::makeFour, null);
        console.log(w2 + " " + w2none + " " + w4 + " " + w4none);
        List<MaybeMaker> makers = List.<MaybeMaker>of(NullableGenericsGlobal::makeMaybe);
        List<@Nullable OnMaybeOr> ors = Core.<@Nullable OnMaybeOr>listOf(NullableGenericsGlobal::onMaybeOr, null);
        MaybeMaker maker0 = Core.listGet(makers, 0);
        console.log(callOr(maker0.apply(2), 8) + " " + makeOr(Core.listGet(makers, 0), 0, 8) + " " + onOr(Core.listGet(ors, 0), NullableGenericsGlobal::halveOr) + " " + onOr(Core.listGet(ors, 1), NullableGenericsGlobal::halveOr));
        List<@Nullable Make<@Nullable Integer>> halves = Core.<@Nullable Make<@Nullable Integer>>listOf(NullableGenericsGlobal::halveOr, null);
        List<@Nullable Make<@Nullable Integer>> nullFirst = Core.<@Nullable Make<@Nullable Integer>>listOf(null, NullableGenericsGlobal::halveOr);
        @Nullable Make<@Nullable Integer> g2 = firstOf(halves);
        @Nullable Make<@Nullable Integer> g2none = firstOf(nullFirst);
        console.log(mapOr(g2, 8) + " " + mapOr(g2, 5) + " " + mapOr(g2none, 8));
        List<@Nullable Make<@Nullable Make<@Nullable Integer>>> makers2 = Core.<@Nullable Make<@Nullable Make<@Nullable Integer>>>listOf(NullableGenericsGlobal::makeMapper, null);
        Make<@Nullable Make<@Nullable Integer>> g3 = NullableGenericsGlobal.<Make<@Nullable Make<@Nullable Integer>>>same(NullableGenericsGlobal::makeMapper);
        @Nullable Make<@Nullable Make<@Nullable Integer>> g4 = firstOf(makers2);
        @Nullable Make<@Nullable Make<@Nullable Integer>> g4none = firstOf(Core.<@Nullable Make<@Nullable Make<@Nullable Integer>>>listOf((Make<@Nullable Make<@Nullable Integer>>) null));
        console.log(mapOr(g3.apply(1), 6) + " " + mapOr(g3.apply(0), 6) + " " + makeMapOr(g4, 1, 2) + " " + makeMapOr(g4, 0, 2) + " " + makeMapOr(g4none, 1, 2));
        List<@Nullable OnOr<@Nullable Make<@Nullable Integer>>> onMappers = Core.<@Nullable OnOr<@Nullable Make<@Nullable Integer>>>listOf(NullableGenericsGlobal::onMapper);
        @Nullable OnOr<@Nullable Make<@Nullable Integer>> q5 = firstOf(onMappers);
        int w2m = NullableGenericsGlobal.<Make<@Nullable Integer>>callWith(NullableGenericsGlobal::mapSix, NullableGenericsGlobal::halveOr);
        int w2mNone = NullableGenericsGlobal.<Make<@Nullable Integer>>callWith(NullableGenericsGlobal::mapSix, null);
        console.log(onMapOr(q5, NullableGenericsGlobal::halveOr) + " " + onMapOr(q5, null) + " " + w2m + " " + w2mNone);
        List<@Nullable IntMaybe> bag = new ArrayList<>();
        bag.add(null);
        bag.add(NullableGenericsGlobal::halveOr);
        Core.listSet(bag, 0, makeMaybe(1));
        bag.add(makeMaybe(0));
        @Nullable MaybeMaker someMaker = NullableGenericsGlobal::makeMaybe;
        Map<String, @Nullable MaybeMaker> byName = Core.mapConstructor(List.<Entry<String, @Nullable MaybeMaker>>of(new SimpleImmutableEntry<String, @Nullable MaybeMaker>("m", someMaker), new SimpleImmutableEntry<String, @Nullable MaybeMaker>("n", null)));
        Map<String, @Nullable OnMaybeOr> onBuilder = new LinkedHashMap<>();
        onBuilder.put("o", NullableGenericsGlobal::onMaybeOr);
        onBuilder.put("p", null);
        Perch<MaybeMaker> perch = new Perch<MaybeMaker>(NullableGenericsGlobal::makeMaybe);
        perch.held = null;
        int wasEmpty = makeOr(perch.held, 1, 4);
        perch.held = NullableGenericsGlobal::makeMaybe;
        List<@Nullable IntMaybe> bagged = Core.listCopyOf(bag);
        console.log(callOr(Core.listGet(bag, 0), 6) + " " + callOr(Core.listGet(bag, 1), 7) + " " + callOr(Core.listGet(bagged, 2), 6) + " " + bag.size());
        console.log(makeOr(byName.getOrDefault("m", null), 1, 2) + " " + makeOr(byName.getOrDefault("m", null), 0, 2) + " " + makeOr(byName.getOrDefault("n", null), 1, 2));
        console.log(onOr(onBuilder.getOrDefault("o", null), NullableGenericsGlobal::halveOr) + " " + onOr(onBuilder.getOrDefault("o", null), null) + " " + onOr(onBuilder.getOrDefault("p", null), NullableGenericsGlobal::halveOr) + " " + wasEmpty + " " + makeOr(perch.held, 1, 8));
        List<@Nullable Make<@Nullable Integer>> mbag = new ArrayList<>();
        mbag.add(null);
        mbag.add(NullableGenericsGlobal::halveOr);
        Core.listSet(mbag, 0, makeMapper(1));
        Map<String, @Nullable Make<@Nullable Integer>> byKey = Core.mapConstructor(List.<Entry<String, @Nullable Make<@Nullable Integer>>>of(new SimpleImmutableEntry<String, @Nullable Make<@Nullable Integer>>("h", makeMapper(1)), new SimpleImmutableEntry<String, @Nullable Make<@Nullable Integer>>("n", null)));
        console.log(mapOr(Core.listGet(mbag, 0), 6) + " " + mapOr(Core.listGet(mbag, 1), 7) + " " + mbag.size() + " " + mapOr(byKey.getOrDefault("h", null), 4) + " " + mapOr(byKey.getOrDefault("n", null), 4));
        @Nullable String noString = null;
        Cell<String> stored = new Cell<String>(null);
        @Nullable String wasHeld = stored.held;
        stored.held = "c";
        @Nullable String part = NullableGenericsGlobal.<String>eitherOr(noString, "b");
        String t9 = (part == null ? "null" : part) + " ";
        @Nullable String part2 = eitherOr("a", "b");
        String t10 = t9 + (part2 == null ? "null" : part2) + " ";
        @Nullable String part3 = NullableGenericsGlobal.<String>eitherOr(noString, noString);
        String t11 = t10 + (part3 == null ? "null" : part3) + " ";
        @Nullable String part4 = wasHeld;
        String t12 = t11 + (part4 == null ? "null" : part4) + " ";
        @Nullable String part5 = heldNow(stored);
        console.log(t12 + (part5 == null ? "null" : part5));
        List<Integer> some = List.<Integer>of(3, 1, 2);
        console.log(firstIsNull(some) + " " + anyNull(some) + " " + countNulls(some) + " " + madeNull(() -> 1));
    }
}
