package generic_references;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.List;
import java.util.Map.Entry;
import java.util.function.BiFunction;
import java.util.function.DoubleUnaryOperator;
import java.util.function.Function;
import java.util.function.IntFunction;
import java.util.function.IntPredicate;
import java.util.function.IntUnaryOperator;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class GenericReferencesGlobal {
    private GenericReferencesGlobal() {}

    public static <T> T identity(T x) {
        return x;
    }

    public static <T> boolean isPresent(@Nullable T x) {
        return x != null;
    }

    static <A, B> Entry<A, B> pairOf(A a, B b) {
        return new SimpleImmutableEntry<A, B>(a, b);
    }

    public static <T> List<T> single(T x) {
        return Core.<T>listOf(x);
    }

    public static <T> List<T> nothing() {
        return Core.<T>listOf();
    }

    static int apply(IntOp f, int x) {
        return f.apply(x);
    }

    static <T> T twice(Function<T, T> f, T x) {
        return f.apply(f.apply(x));
    }

    static <T> Function<T, T> sameOf() {
        return item -> identity(item);
    }

    static <T> List<T> keepAll(List<T> xs) {
        Function<T, T> f = item -> identity(item);
        return Core.listMapObjToObj(xs, f);
    }

    static int orLess(@Nullable IntUnaryOperator f, int x) {
        if (f != null) {
            return f.applyAsInt(x);
        } else {
            return -1;
        }
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("generic_references"));
        Function<String, String> m = item -> identity(item);
        IntOp op = x -> identity(x);
        IntPredicate present = item -> isPresent(item);
        BiFunction<String, Integer, Entry<String, Integer>> pairs2 = (key, value) -> pairOf(key, value);
        IntFunction<List<Integer>> one = item -> single(item);
        Supplier<List<String>> none = () -> nothing();
        IntUnaryOperator explicit = item -> identity(item);
        @Nullable IntUnaryOperator maybe = item -> identity(item);
        console.log("lets " + m.apply("a") + " " + op.apply(1) + " " + present.test(2) + " " + pairs2.apply("k", 3).getKey() + " " + Core.listGet(one.apply(4), 0) + " " + none.get().size() + " " + explicit.applyAsInt(5) + " " + orLess(maybe, 6));
        Holder holder = new Holder(x -> identity(x), x -> identity(x));
        List<IntOp> ops = List.<IntOp>of(x -> identity(x), op);
        console.log("places " + apply(x -> identity(x), 7) + " " + holder.op.apply(8) + " " + holder.same.apply("h") + " " + Core.listGet(ops, 0).apply(9) + " " + GenericReferencesGlobal.<Integer>sameOf().apply(10) + " " + twice(item -> identity(item), 11));
        IntUnaryOperator ofInt = GenericReferencesGlobal.<Integer>sameOf()::apply;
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
        Function<Boolean, Entry<String, Boolean>> pairer = box.pairer();
        console.log("methods " + wrap.apply(13).value + " " + Boxes.wrap(14).value + " " + pairs.apply(15).getKey() + pairs.apply(15).getValue() + " " + box.pairWith(16).getValue() + " " + box.mapped(item -> identity(item)).value + " " + box.selfMapper().apply("w") + " " + pairer.apply(true).getValue());
    }
}
