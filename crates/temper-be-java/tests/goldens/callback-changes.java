package callback_changes;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.function.BiFunction;
import java.util.function.Function;
import java.util.function.IntBinaryOperator;
import java.util.function.IntFunction;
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
import temper.core.LateInit;
import temper.core.Nullable;

public final class CallbackChangesGlobal {
    private CallbackChangesGlobal() {}

    static final List<Integer> f;
    static int peeks;
    static final List<Integer> g;
    static final List<String> w;
    static final List<String> v;
    static final List<Integer> h;
    static final List<Integer> j;
    static final List<Integer> k;
    static final List<Integer> r;
    static final List<String> x;
    static final List<String> y;
    static final List<String> z;
    static final List<String> jw;
    static final List<Integer> nest;
    static Generator<String> current;
    static String spoken;
    static List<String> spokenList;
    static Wrapped wrapped;
    static final List<Integer> t;
    static final List<Integer> u;
    static final List<Integer> s;

    static String show(List<Integer> ls) {
        return Core.listJoinInt(ls, ",", n -> Integer.toString(n));
    }

    static List<String> words(int n) {
        List<String> w = new ArrayList<>();
        {
            int i = 0;
            while (i < n) {
                w.add("w" + i);
                i = i + 1;
            }
        }
        return w;
    }

    static String showWords(List<String> ls) {
        return Core.listJoinObj(ls, ",", s -> s);
    }

    static <L extends List<Integer>> int total(L ls) {
        return Core.listedReduceIntToInt(ls, 0, (sum, n) -> sum + n);
    }

    static <M extends Map<String, Integer>> int totalValues(M m) {
        return Core.listedReduceObjToInt(Core.mappedToList(m), 0, (sum, e) -> sum + e.getValue());
    }

    static <T extends @Nullable Object> Generator<T> generated(Supplier<Generator<T>> make) {
        return make.get();
    }

    static Generator<String> fresh() {
        Supplier<Generator<String>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class ICell {
                int value;
            }
            final ICell i = new ICell();
            i.value = 0;
            Function<Generator<String>, Result<String>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            i.value = 0;
                            caseIndex.value = 1;
                            break;
                        case 1:
                            if (i.value < 1) {
                                caseIndex.value = 2;
                            } else {
                                caseIndex.value = -1;
                            }
                            break;
                        case 2:
                            caseIndex.value = 3;
                            return new ValueResult<>(showWords(words(1)));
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

    static String stepped(Generator<String> g) {
        List<String> got = new ArrayList<>();
        Result<String> r = g.get();
        if (r instanceof ValueResult) {
            got.add(((ValueResult<String>) r).value);
        }
        if (got.isEmpty()) {
            return "done";
        } else {
            return Core.listGet(got, 0);
        }
    }

    static String keptText(String s, Hook cb) {
        cb.apply();
        return s;
    }

    static int keptLength(List<String> ls, Hook cb) {
        cb.apply();
        return ls.size();
    }

    static String fromLocal() {
        class MineCell {
            @LateInit String value;
        }
        final MineCell mine = new MineCell();
        mine.value = showWords(words(2));
        Hook fn = () -> {
            mine.value = "p";
        };
        String a = keptText(mine.value, fn);
        Hook fn2 = () -> {
            mine.value = "q";
        };
        String b = new Keeper().keep(mine.value, fn2);
        Hook fn3 = () -> {
            mine.value = "r";
        };
        Kept c = new Kept(mine.value, fn3);
        return a + " " + b + " " + c.s + " " + mine.value;
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("callback_changes"));
        List<Integer> b = new ArrayList<>(List.<Integer>of(1, 2));
        Core.listAddAll(b, b);
        List<Integer> c = new ArrayList<>(List.<Integer>of(1, 2));
        Core.listAddAll(c, c, 1);
        List<Integer> d = new ArrayList<>(List.<Integer>of(1, 2, 3));
        List<Integer> removed = Core.listSplice(d, 1, 1, d);
        console.log("self " + show(b) + " " + show(c) + " " + show(d) + " " + show(removed));
        List<Integer> e = new ArrayList<>(List.<Integer>of(1, 2));
        List<Integer> kept = Core.listFilterInt(e, n -> n > 0);
        e.add(3);
        console.log("filter " + show(kept) + " " + show(e));
        f = new ArrayList<>(List.<Integer>of(3, 1, 2));
        peeks = 0;
        Comparator<Integer> fn2 = (a, z2) -> {
            peeks = peeks + f.size();
            return a - z2;
        };
        Core.listSortInt(f, fn2::compare);
        console.log("peeking " + show(f));
        g = new ArrayList<>(List.<Integer>of(1, 2));
        IntBinaryOperator fn3 = (sum, n) -> {
            if (g.size() < 4) {
                g.add(9);
            }
            return sum * 10 + n;
        };
        int grown = Core.listedReduceIntToInt(g, 0, fn3);
        console.log("reduceFrom growing " + grown);
        w = words(3);
        Function<String, String> fn4 = s2 -> {
            if (w.size() > 1) {
                Core.listRemoveLast(w);
            }
            return s2;
        };
        List<String> shrunk = Core.listMapObjToObj(w, fn4);
        console.log("map shrinking " + showWords(shrunk));
        v = words(3);
        BiFunction<String, String, String> fn5 = (acc, s2) -> {
            if (v.size() > 1) {
                Core.listRemoveLast(v);
            }
            return acc + s2;
        };
        String all = Core.listedReduceObj(v, fn5::apply);
        console.log("reduce shrinking " + all);
        h = new ArrayList<>(List.<Integer>of(1, 2));
        IntPredicate fn6 = n -> {
            if (h.size() < 4) {
                h.add(9);
            }
            return true;
        };
        List<Integer> filtered = Core.listFilterInt(h, fn6);
        console.log("filter growing " + show(filtered));
        j = new ArrayList<>(List.<Integer>of(1, 2));
        IntFunction<String> fn7 = n -> {
            if (j.size() < 4) {
                j.add(9);
            }
            return Integer.toString(n);
        };
        String joined = Core.listJoinInt(j, ",", fn7);
        console.log("join growing " + joined);
        k = new ArrayList<>(List.<Integer>of(1, 2, 3));
        IntUnaryOperator fn8 = n -> {
            if (n == 1) {
                Core.listSet(k, 1, 7);
            }
            return n;
        };
        List<Integer> seen = Core.listMapIntToInt(k, fn8);
        console.log("map setting " + show(seen));
        r = new ArrayList<>(List.<Integer>of(1, 2, 3, 4));
        IntBinaryOperator fn9 = (sum, n) -> {
            Core.listRemoveLast(r);
            return sum * 10 + n;
        };
        int fromIndex = Core.listedReduceIntToInt(Core.listFrom(r, 1), 0, fn9);
        console.log("reduceFromIndex shrinking " + fromIndex);
        x = words(4);
        Function<String, String> fn10 = s2 -> {
            if (s2.equals("w1")) {
                Core.listSplice(x, 0, 1);
            }
            return s2;
        };
        List<String> skipping = Core.listMapObjToObj(x, fn10);
        console.log("map removing before " + showWords(skipping) + " " + showWords(x));
        y = words(3);
        Function<String, String> fn11 = s2 -> {
            y.clear();
            return s2;
        };
        List<String> cleared = Core.listMapObjToObj(y, fn11);
        console.log("map clearing " + showWords(cleared) + " " + y.size());
        z = words(3);
        Predicate<String> fn12 = s2 -> {
            if (z.size() > 1) {
                Core.listRemoveLast(z);
            }
            return true;
        };
        List<String> fewer = Core.listFilterObj(z, fn12);
        console.log("filter shrinking " + showWords(fewer));
        jw = words(2);
        Function<String, String> fn13 = s2 -> {
            if (jw.size() < 4) {
                jw.add("x" + jw.size());
            }
            return s2;
        };
        String joinedWords = Core.listJoinObj(jw, ",", fn13);
        console.log("join growing words " + joinedWords);
        nest = new ArrayList<>(List.<Integer>of(1, 2));
        IntFunction<String> fn14 = n -> {
            IntFunction<String> fn15 = m -> {
                if (nest.size() < 5) {
                    nest.add(m * 10);
                }
                return Integer.toString(m);
            };
            return Core.listJoinInt(nest, "", fn15);
        };
        List<String> outer = Core.listMapIntToObj(nest, fn14);
        console.log("nested " + showWords(outer) + " " + show(nest));
        Map<String, Integer> counts = Core.mapConstructor(List.<Entry<String, Integer>>of(new SimpleImmutableEntry<String, Integer>("a", 1), new SimpleImmutableEntry<String, Integer>("b", 2)));
        console.log("type parameters " + total(List.<Integer>of(1, 2, 3)) + " " + totalValues(counts));
        current = fresh();
        Supplier<Generator<String>> fn15 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class ICell {
                int value;
            }
            final ICell i = new ICell();
            i.value = 0;
            Function<Generator<String>, Result<String>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            i.value = 0;
                            caseIndex.value = 1;
                            break;
                        case 1:
                            if (i.value < 2) {
                                caseIndex.value = 2;
                            } else {
                                caseIndex.value = -1;
                            }
                            break;
                        case 2:
                            if (i.value == 1) {
                                caseIndex.value = 3;
                            } else {
                                caseIndex.value = 5;
                            }
                            break;
                        case 3:
                            current = fresh();
                            caseIndex.value = 4;
                            break;
                        case 4:
                            i.value = i.value + 1;
                            caseIndex.value = 1;
                            break;
                        case 5:
                            caseIndex.value = 4;
                            return new ValueResult<>("first");
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        current = generated(fn15);
        String firstStep = stepped(current);
        String lastStep = stepped(current);
        console.log("generator reassigning " + firstStep + " " + lastStep + " " + stepped(current));
        spoken = showWords(words(3));
        spokenList = List.copyOf(words(3));
        wrapped = new Wrapped(showWords(words(2)));
        Hook fn16 = () -> {
            spoken = "x";
        };
        String fromModule = keptText(spoken, fn16);
        Hook fn17 = () -> {
            spokenList = List.<String>of();
        };
        int fromModuleList = keptLength(spokenList, fn17);
        Hook fn18 = () -> {
            wrapped = new Wrapped("y");
        };
        String fromField = keptText(wrapped.s, fn18);
        console.log("arguments " + fromModule + " " + fromModuleList + " " + fromField + " " + fromLocal() + " " + spoken);
        t = new ArrayList<>(List.<Integer>of(3, 1, 2));
        Comparator<Integer> fn19 = (a, z2) -> {
            Core.listSet(t, 0, 99);
            return a - z2;
        };
        Core.listSortInt(t, fn19::compare);
        u = new ArrayList<>(List.<Integer>of(3, 1, 2));
        Comparator<Integer> fn20 = (a, z2) -> {
            int last = Core.listRemoveLast(u);
            u.add(last + 10);
            return a - z2;
        };
        Core.listSortInt(u, fn20::compare);
        console.log("same length " + show(t) + " " + show(u));
        s = new ArrayList<>(List.<Integer>of(3, 1, 2));
        Comparator<Integer> fn21 = (a, z2) -> {
            if (s.size() < 40) {
                s.add(0);
            }
            return a - z2;
        };
        Core.listSortInt(s, fn21::compare);
        console.log("sorted " + s.size());
    }
}
