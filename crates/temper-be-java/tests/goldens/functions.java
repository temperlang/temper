package functions;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.Optional;
import java.util.function.BiConsumer;
import java.util.function.BiFunction;
import java.util.function.Function;
import java.util.function.IntBinaryOperator;
import java.util.function.IntPredicate;
import java.util.function.IntUnaryOperator;
import java.util.function.Predicate;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.Nullable;

public final class FunctionsGlobal {
    private FunctionsGlobal() {}

    static final Console console;
    static String seen;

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

    static <T> T listFirstOr(List<T> ls, T d) {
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

    static <T, O> O listFirstThrough(List<T> ls, Function<T, O> f) {
        return f.apply(Core.listGet(ls, 0));
    }

    static List<Integer> kept(List<Integer> xs, Predicate<Integer> keep) {
        return Core.listFilterInt(xs, keep::test);
    }

    static List<Integer> ordered(List<Integer> xs, Comparator<Integer> order) {
        return Core.listSortedInt(xs, order::compare);
    }

    static int summed(List<Integer> xs, BiFunction<Integer, Integer, Integer> add) {
        return Core.listedReduceIntToInt(xs, 0, add::apply);
    }

    static List<String> shown(Map<String, Integer> m, BiFunction<String, Integer, String> show) {
        return Core.mappedToListWith(m, show);
    }

    static void visited(Map<String, Integer> m, BiConsumer<String, Integer> see) {
        Core.mappedForEach(m, see);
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
        List<Integer> ns = List.<Integer>of(5, 2, 8, 1, 4);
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
                @Nullable List<Counter> value;
            }
            final FsCell fs = new FsCell();
            fs.value = null;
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
        Map<String, Integer> named = Core.mapConstructor(List.<Entry<String, Integer>>of(new SimpleImmutableEntry<String, Integer>("a", 1), new SimpleImmutableEntry<String, Integer>("b", 2)));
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
        BiConsumer<String, Integer> fn23 = (k, v) -> {
            seen = seen + k;
        };
        visited(named, fn23);
        console.log("roles " + Core.listJoinInt(odd, ",", n -> Integer.toString(n)) + " " + Core.listGet(down, 0) + " " + sum + " " + Core.listJoinObj(pairs, ",", e -> e) + " " + seen + " " + viaOrder.apply(1, 2) + " " + Core.listGet(back, 0));
        console.log("adapted " + orZero(4) + " " + orLess(maybeRef, 1) + " " + orLess(maybeVal, 2));
    }
}
