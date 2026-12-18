package generic_references;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.function.BiFunction;
import java.util.function.Function;
import java.util.function.IntFunction;
import java.util.function.IntPredicate;
import java.util.function.IntUnaryOperator;
import java.util.function.Supplier;
import java.util.function.ToIntFunction;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class GenericReferencesGlobal {
    private GenericReferencesGlobal() {}

    static final Console console;
    static final IntUnaryOperator ofInt;

    public static <T extends @Nullable Object> T identity(T x) {
        return x;
    }

    public static <T> boolean isPresent(@Nullable T x) {
        return x != null;
    }

    static <A extends @Nullable Object, B extends @Nullable Object> Entry<A, B> pairOf(A a, B b) {
        return new SimpleImmutableEntry<A, B>(a, b);
    }

    public static <T extends @Nullable Object> List<T> single(T x) {
        return Core.<T>listOf(x);
    }

    public static <T extends @Nullable Object> List<T> nothing() {
        return Core.<T>listOf();
    }

    static int apply(IntOp f, int x) {
        return f.apply(x);
    }

    static <T extends @Nullable Object> T twice(Function<T, T> f, T x) {
        return f.apply(f.apply(x));
    }

    static <T extends @Nullable Object> Function<T, T> sameOf() {
        return item -> identity(item);
    }

    static <T extends @Nullable Object> List<T> keepAll(List<T> xs) {
        Function<T, T> f = item -> identity(item);
        return Core.listMapObjToObj(xs, f);
    }

    static int orLess(@Nullable Function<Integer, Integer> f, int x) {
        if (f != null) {
            return f.apply(x);
        } else {
            return -1;
        }
    }

    static int incr(int n) {
        return n + 1;
    }

    static int lifted(IntUnaryOperator f, int x) {
        return f.applyAsInt(x);
    }

    static <T extends @Nullable Object> @Nullable Function<T, T> maybeOf(boolean keep) {
        if (keep) {
            return item -> identity(item);
        } else {
            return null;
        }
    }

    static <T extends @Nullable Object> List<Function<T, T>> allOf() {
        return List.<Function<T, T>>of(item -> identity(item), item2 -> identity(item2));
    }

    static void nestedRoles() {
        IntUnaryOperator plus = GenericReferencesGlobal::incr;
        List<Function<Integer, Integer>> ops = List.<Function<Integer, Integer>>of(plus::applyAsInt, ofInt::applyAsInt, GenericReferencesGlobal::incr);
        IntUnaryOperator first = Core.listGet(ops, 0)::apply;
        Map<String, Function<Integer, Integer>> byName = Core.mapConstructor(List.<Entry<String, Function<Integer, Integer>>>of(new SimpleImmutableEntry<String, Function<Integer, Integer>>("plus", plus::applyAsInt), new SimpleImmutableEntry<String, Function<Integer, Integer>>("same", ofInt::applyAsInt)));
        IntUnaryOperator fallback = byName.getOrDefault("none", plus::applyAsInt)::apply;
        List<Function<Integer, Integer>> fromList = GenericReferencesGlobal.<Integer>allOf();
        @Nullable Function<Integer, Integer> maybeInt = GenericReferencesGlobal.<Integer>maybeOf(true);
        @Nullable Function<Integer, Integer> noneInt = GenericReferencesGlobal.<Integer>maybeOf(false);
        @Nullable Function<Integer, Integer> mine = plus::applyAsInt;
        Pack<Integer> pack = new Pack<Integer>(List.<Function<Integer, Integer>>of(plus::applyAsInt), null);
        pack.last = plus::applyAsInt;
        Box<Function<Integer, Integer>> held = new Box<Function<Integer, Integer>>(plus::applyAsInt);
        Cell<Function<Integer, Integer>> cell = new Cell<Function<Integer, Integer>>(ofInt::applyAsInt);
        cell.value = plus::applyAsInt;
        ToIntFunction<Function<Integer, Integer>> lift = f -> f.apply(30);
        IntLift liftNamed = f2 -> f2.applyAsInt(31);
        Supplier<Function<Integer, Integer>> give = () -> plus::applyAsInt;
        List<Integer> ones = Core.listMapObjToInt(ops, f3 -> f3.apply(1));
        int total = 0;
        {
            int length = ops.size();
            int i = 0;
            while (i < length) {
                IntUnaryOperator f4 = Core.listGet(ops, i)::apply;
                i = i + 1;
                total = total + f4.applyAsInt(2);
            }
        }
        console.log("nested " + Core.listGet(ops, 1).apply(20) + " " + first.applyAsInt(21) + " " + lifted(Core.listGet(ops, 2)::apply, 22) + " " + byName.getOrDefault("plus", ofInt::applyAsInt).apply(23) + " " + fallback.applyAsInt(24) + " " + Core.listGet(fromList, 0).apply(25));
        console.log("nested " + orLess(maybeInt, 26) + " " + orLess(noneInt, 27) + " " + orLess(mine, 28) + " " + Core.listGet(pack.fs, 0).apply(29) + " " + orLess(pack.last, 30) + " " + held.value.apply(33) + " " + lifted(held.value::apply, 34));
        console.log("nested " + lift.applyAsInt(plus::applyAsInt) + " " + liftNamed.apply(plus) + " " + give.get().apply(32) + " " + Core.listJoinInt(ones, ",", n -> Integer.toString(n)) + " " + total + " " + cell.value.apply(35) + " " + Core.listGet(GenericReferencesGlobal.<Function<Integer, Integer>>single(plus::applyAsInt), 0).apply(40));
    }

    static {
        console = Core.getConsole(Logger.getLogger("generic_references"));
        Function<String, String> m = item -> identity(item);
        IntOp op = x -> identity(x);
        IntPredicate present = item -> isPresent(item);
        BiFunction<String, Integer, Entry<String, Integer>> pairs2 = (key, value) -> pairOf(key, value);
        IntFunction<List<Integer>> one = item -> single(item);
        Supplier<List<String>> none = () -> GenericReferencesGlobal.<String>nothing();
        IntUnaryOperator explicit = item -> identity(item);
        @Nullable Function<Integer, Integer> maybe = item -> identity(item);
        console.log("lets " + m.apply("a") + " " + op.apply(1) + " " + present.test(2) + " " + pairs2.apply("k", 3).getKey() + " " + Core.listGet(one.apply(4), 0) + " " + none.get().size() + " " + explicit.applyAsInt(5) + " " + orLess(maybe, 6));
        Holder holder = new Holder(x -> identity(x), x -> identity(x));
        List<IntOp> ops = List.<IntOp>of(x -> identity(x), op);
        console.log("places " + apply(x -> identity(x), 7) + " " + holder.op.apply(8) + " " + holder.same.apply("h") + " " + Core.listGet(ops, 0).apply(9) + " " + GenericReferencesGlobal.<Integer>sameOf().apply(10) + " " + twice(item -> identity(item), 11));
        ofInt = GenericReferencesGlobal.<Integer>sameOf()::apply;
        IntUnaryOperator boxed = new Box<Integer>(4).selfMapper()::apply;
        Twin<Integer> twin = new Twin<Integer>(ofInt::applyAsInt);
        IntUnaryOperator fromField = twin.f::apply;
        console.log("instantiated " + ofInt.applyAsInt(13) + " " + boxed.applyAsInt(14) + " " + twin.f.apply(15) + " " + fromField.applyAsInt(16) + " " + twice(GenericReferencesGlobal.<Integer>sameOf()::apply, 17) + " " + Core.float64ToString(new Box<Double>(2.5).selfMapper().apply(1.5)));
        List<Integer> ns = List.<Integer>of(1, 2, 3);
        List<Integer> same = Core.listMapIntToInt(ns, item -> identity(item));
        List<String> kept = keepAll(List.<String>of("x", "y"));
        List<Box<Integer>> wrapped = Core.listMapIntToObj(ns, item -> Boxes.wrap(item));
        console.log("generic calls " + Core.listJoinInt(same, ",", n -> Integer.toString(n)) + " " + Core.listJoinObj(kept, ",", s2 -> s2) + " " + Core.listGet(wrapped, 2).value);
        Same<String> s = x -> identity(x);
        Function<String, String> back = s::apply;
        Same<Integer> direct = arg0 -> identity(arg0);
        Same<Boolean> inferred = arg0 -> identity(arg0);
        console.log("converted " + back.apply("b") + " " + direct.apply(12) + " " + inferred.apply(true));
        IntFunction<Box<Integer>> wrap = item -> Boxes.wrap(item);
        Box<String> box = new Box<String>("v");
        Box<String> receiver = box;
        IntFunction<Entry<String, Integer>> pairs = item -> receiver.pairWith(item);
        Function<Boolean, Entry<String, Boolean>> pairer = box.<Boolean>pairer();
        console.log("methods " + wrap.apply(13).value + " " + Boxes.wrap(14).value + " " + pairs.apply(15).getKey() + pairs.apply(15).getValue() + " " + box.pairWith(16).getValue() + " " + box.mapped(item -> identity(item)).value + " " + box.selfMapper().apply("w") + " " + pairer.apply(true).getValue());
        nestedRoles();
    }
}
