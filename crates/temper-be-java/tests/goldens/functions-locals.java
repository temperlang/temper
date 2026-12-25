package locals;

import java.util.ArrayList;
import java.util.List;
import java.util.function.IntUnaryOperator;
import java.util.function.ObjIntConsumer;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class LocalsGlobal {
    private LocalsGlobal() {}

    static final Console console;

    static String show(List<Integer> x) {
        List<String> s = new ArrayList<>();
        s.add("[");
        String c = "";
        {
            int i = 0;
            while (i < x.size()) {
                s.add(c);
                s.add(Integer.toString(Core.listGet(x, i)));
                c = ", ";
                i = i + 1;
            }
        }
        s.add("]");
        return Core.listJoinObj(s, "", v -> v);
    }

    static <T extends @Nullable Object> T nestBlock(Supplier<T> b) {
        return b.get();
    }

    static void nestBlockVoid(BlockBody b) {
        b.apply();
    }

    static void constantCapture(List<Integer> x, int a) {
        int b = a * 1;
        List<Integer> out = Core.listMapIntToInt(x, n -> n + b);
        console.log("constantCapture = " + show(out));
    }

    static void constantCaptureNested(List<Integer> x, int a) {
        int b = a * 1;
        List<Integer> out = nestBlock(() -> Core.listMapIntToInt(x, n -> n + b));
        console.log("constantCaptureNested = " + show(out));
    }

    static void mutableCapture(List<Integer> x) {
        class SumCell {
            int value;
        }
        final SumCell sum = new SumCell();
        sum.value = 0;
        IntUnaryOperator fn = n -> {
            sum.value = sum.value + n;
            return sum.value;
        };
        List<Integer> out = Core.listMapIntToInt(x, fn);
        console.log("mutableCapture = " + show(out) + "; sum=" + sum.value);
    }

    static void mutableCaptureNested(List<Integer> x) {
        class SumCell {
            int value;
        }
        final SumCell sum = new SumCell();
        sum.value = 0;
        Supplier<List<Integer>> fn = () -> {
            IntUnaryOperator fn2 = n -> {
                sum.value = sum.value + n;
                return sum.value;
            };
            return Core.listMapIntToInt(x, fn2);
        };
        List<Integer> out = nestBlock(fn);
        console.log("mutableCaptureNested = " + show(out) + "; sum=" + sum.value);
    }

    public static void thresh(List<Integer> values, int value) {
        class Value2Cell {
            int value;
        }
        final Value2Cell value2 = new Value2Cell();
        value2.value = value;
        value2.value = value2.value + 1;
        List<Integer> result = Core.listFilterInt(values, it -> it > value2.value);
        console.log("thresh length = " + result.size());
    }

    public static void thresh2(List<Integer> values, int value) {
        class Value2Cell {
            int value;
        }
        final Value2Cell value2 = new Value2Cell();
        value2.value = value;
        value2.value = value2.value + 1;
        List<Integer> result = Core.listFilterInt(values, it -> it > value2.value);
        console.log("thresh2 length = " + result.size());
    }

    static void selfRecursion(List<Integer> x) {
        class MapperGroup {
            void mapper(int i, List<Integer> out) {
                if (i < x.size()) {
                    out.add(Core.listGet(x, i) * 2);
                    mapper(i + 1, out);
                }
            }
        }
        MapperGroup mapperGroup = new MapperGroup();
        Fns.IntObjConsumer<List<Integer>> mapper = mapperGroup::mapper;
        List<Integer> out2 = new ArrayList<>();
        mapper.accept(0, out2);
        console.log("selfRecursion = " + show(out2));
    }

    static void selfRecursionNested(List<Integer> x) {
        class MapperGroup {
            void mapper(int i, List<Integer> out) {
                BlockBody fn2 = () -> {
                    if (i < x.size()) {
                        out.add(Core.listGet(x, i) * 2);
                        mapper(i + 1, out);
                    }
                };
                nestBlockVoid(fn2);
            }
        }
        MapperGroup mapperGroup = new MapperGroup();
        Fns.IntObjConsumer<List<Integer>> mapper = mapperGroup::mapper;
        List<Integer> out2 = new ArrayList<>();
        mapper.accept(0, out2);
        console.log("selfRecursionNested = " + show(out2));
    }

    static void mutualRecursion(List<Integer> x) {
        class WalkerGroup {
            void walker(int i, List<Integer> out) {
                if (i < x.size()) {
                    putter(i, out);
                }
            }

            void putter(int i2, List<Integer> out2) {
                out2.add(Core.listGet(x, i2) * 2);
                walker(i2 + 1, out2);
            }
        }
        WalkerGroup walkerGroup = new WalkerGroup();
        Fns.IntObjConsumer<List<Integer>> walker = walkerGroup::walker;
        List<Integer> out3 = new ArrayList<>();
        walker.accept(0, out3);
        console.log("mutualRecursion = " + show(out3));
    }

    static int sumTallies(int n) {
        Fns.ObjObjObjFunction<Tally, Tally, Tally, Tally> add = (a, b, c) -> new Tally(a.n + b.n + c.n);
        Fns.ObjIntObjFunction<Tally, Tally, Tally> scale = (a2, k, b2) -> new Tally((a2.n + b2.n) * k);
        return add.apply(new Tally(n), scale.apply(new Tally(n), 2, new Tally(n)), new Tally(n)).n;
    }

    static <T extends @Nullable Object> T pickOf(T a, T b, T c, int i) {
        Fns.ObjObjObjFunction<T, T, T, T> pick = (x, y, z) -> {
            if (i == 0) {
                return x;
            } else if (i == 1) {
                return y;
            } else {
                return z;
            }
        };
        return pick.apply(a, b, c);
    }

    static String kinds(int n) {
        List<String> out = new ArrayList<>();
        Fns.ObjObjObjFunction<Long, Boolean, @Nullable Integer, String> describe = (a, b, c) -> Long.toString(a) + " " + b + " " + (c == null ? -1 : c);
        Fns.ObjIntDoubleToDoubleFunction<String> weigh = (s, i, d) -> (double) i * d + (double) Core.stringCountBetween(s, 0, s.length());
        Fns.ObjObjObjPredicate<String, String, String> joinsTo = (a2, b2, c2) -> (a2 + b2).equals(c2);
        Fns.ObjIntDoubleConsumer<String> note = (a3, b3, c3) -> {
            out.add(a3 + b3 + ":" + Core.float64ToString(c3));
        };
        ObjIntConsumer<String> noteTwo = (a4, k) -> {
            out.add(a4 + k);
        };
        note.accept("w", n, weigh.applyAsDouble("ab", n, 0.5));
        noteTwo.accept("k", n);
        return describe.apply(1234567890123L, n > 1, null) + " " + joinsTo.test("a", "b", "ab") + " " + Core.listJoinObj(out, " ", x -> x);
    }

    static List<Integer> gatherHandlers(Hub<Integer> hub) {
        List<Integer> items = new ArrayList<>();
        {
            int i = 0;
            while (i < 3) {
                int i2 = i;
                hub.onAction(item -> items.add(item + i2));
                i = i + 1;
            }
        }
        return items;
    }

    static {
        console = Core.getConsole(Logger.getLogger("locals"));
        constantCapture(List.<Integer>of(1, 2, 3), 1);
        constantCaptureNested(List.<Integer>of(1, 2, 3), 1);
        mutableCapture(List.<Integer>of(1, 2, 3));
        mutableCaptureNested(List.<Integer>of(1, 2, 3));
        thresh(List.<Integer>of(4, 5, 6), 4);
        thresh2(List.<Integer>of(4, 5, 6), 4);
        selfRecursion(List.<Integer>of(1, 2, 3));
        selfRecursionNested(List.<Integer>of(1, 2, 3));
        mutualRecursion(List.<Integer>of(1, 2, 3));
        console.log("sumTallies = " + sumTallies(1));
        console.log("pickOf = " + pickOf("a", "b", "c", 1));
        console.log("kinds = " + kinds(2));
        console.log("last = " + new Trio<String>("x", "y", "z").last());
        Hub<Integer> hub = new Hub<Integer>();
        List<Integer> items = gatherHandlers(hub);
        hub.actionPerformed(1);
    }
}
