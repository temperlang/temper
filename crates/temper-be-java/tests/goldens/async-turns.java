package async_turns;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.IntBinaryOperator;
import java.util.function.IntFunction;
import java.util.function.IntPredicate;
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

public final class AsyncTurnsGlobal {
    private AsyncTurnsGlobal() {}

    static final Console console;
    public static final Wide wideSum;
    static final Counter c;
    static final CompletableFuture<Integer> gateA;
    static final CompletableFuture<Integer> gateB;
    static final CompletableFuture<@Nullable String> maybeWord;

    public static CompletableFuture<Integer> later(int n) {
        CompletableFuture<Integer> pb = new CompletableFuture<>();
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                int caseIndexLocal = caseIndex.value;
                caseIndex.value = -1;
                switch (caseIndexLocal) {
                    case 0:
                        pb.complete(n * 2);
                        return DoneResult.get();
                    default:
                        return DoneResult.get();
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
        return pb;
    }

    static <T extends @Nullable Object> Generator<T> generated(Supplier<Generator<T>> make) {
        return make.get();
    }

    public static Generator<Optional<? super Object>> ticks(int n, Tick each) {
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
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
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            i.value = 0;
                            caseIndex.value = 1;
                            break;
                        case 1:
                            if (i.value < n) {
                                caseIndex.value = 2;
                            } else {
                                caseIndex.value = -1;
                            }
                            break;
                        case 2:
                            each.apply(i.value);
                            caseIndex.value = 3;
                            return new ValueResult<>(Optional.empty());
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

    public static List<Integer> passing(List<Integer> items, IntPredicate test) {
        return Core.listFilterInt(items, test);
    }

    public static List<Integer> keptOr(List<Integer> items, @Nullable Predicate<Integer> test) {
        if (test != null) {
            return Core.listFilterInt(items, test::test);
        } else {
            return items;
        }
    }

    public static List<Integer> orderedBy(List<Integer> items, Comparator<Integer> order) {
        return Core.listSortedInt(items, order::compare);
    }

    public static <TIn extends @Nullable Object, TOut extends @Nullable Object> List<TOut> mappedAll(List<TIn> items, Function<TIn, TOut> f) {
        return Core.listMapObjToObj(items, f);
    }

    public static IntPredicate above(int n) {
        return i -> i > n;
    }

    public static int guarded(Risky f, int n) {
        try {
            return f.apply(n);
        } catch (RuntimeException ignored) {
            return -1;
        }
    }

    public static int wideApplied(Wide f) {
        return f.apply(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17);
    }

    static <T extends @Nullable Object> Generator<T> startedAt(int start, IntFunction<Generator<T>> make) {
        return make.apply(start);
    }

    public static Generator<Integer> fibonacci() {
        Supplier<Generator<Integer>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class ACell {
                int value;
            }
            final ACell a = new ACell();
            a.value = 0;
            class BCell {
                int value;
            }
            final BCell b = new BCell();
            b.value = 0;
            class NextCell {
                int value;
            }
            final NextCell next = new NextCell();
            next.value = 0;
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            a.value = 0;
                            b.value = 1;
                            caseIndex.value = 1;
                            break;
                        case 1:
                            caseIndex.value = 2;
                            return new ValueResult<>(a.value);
                        case 2:
                            next.value = a.value + b.value;
                            a.value = b.value;
                            b.value = next.value;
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

    public static Generator<Integer> collatz(int start) {
        IntFunction<Generator<Integer>> fn = first -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class NCell {
                int value;
            }
            final NCell n = new NCell();
            n.value = 0;
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            n.value = first;
                            caseIndex.value = 1;
                            break;
                        case 1:
                            caseIndex.value = 2;
                            return new ValueResult<>(n.value);
                        case 2:
                            if (n.value == 1) {
                                caseIndex.value = -1;
                                continue;
                            }
                            if (n.value % 2 == 0) {
                                n.value = n.value / 2;
                            } else {
                                n.value = 3 * n.value + 1;
                            }
                            caseIndex.value = 1;
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        return startedAt(start, fn);
    }

    static List<Integer> take(Generator<Integer> g, int n) {
        List<Integer> taken = new ArrayList<>();
        while (taken.size() < n) {
            Result<Integer> r = g.get();
            if (r instanceof ValueResult) {
                taken.add(((ValueResult<Integer>) r).value);
            } else {
                break;
            }
        }
        return List.copyOf(taken);
    }

    static String shown(List<Integer> ints) {
        return Core.listJoinInt(ints, " ", i -> Integer.toString(i));
    }

    static {
        console = Core.getConsole(Logger.getLogger("async_turns"));
        Generator<Optional<? super Object>> t = ticks(2, i -> console.log("tick " + i));
        t.get();
        t.get();
        t.get();
        List<Integer> passed = passing(List.<Integer>of(1, 2, 3), i -> i != 2);
        console.log("passing " + passed.size());
        wideSum = (a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17) -> a1 + a2 + a3 + a4 + a5 + a6 + a7 + a8 + a9 + a10 + a11 + a12 + a13 + a14 + a15 + a16 + a17;
        Risky fn4 = n -> {
            if (n > 0) {
                return n * 2;
            } else {
                throw Core.bubble();
            }
        };
        Risky risky = fn4;
        List<Integer> down = orderedBy(List.<Integer>of(2, 3, 1), (a, b) -> b - a);
        List<String> tagged = mappedAll(List.<Integer>of(1, 2), i -> "#" + i);
        console.log("shapes " + keptOr(List.<Integer>of(1, 2, 3), null).size() + " " + keptOr(List.<Integer>of(1, 2, 3), above(1)::test).size() + " " + Core.listGet(down, 0) + " " + Core.listGet(tagged, 1) + " " + guarded(risky, 0) + " " + guarded(risky, 4) + " " + wideApplied(wideSum));
        console.log("fibonacci " + shown(take(fibonacci(), 10)));
        console.log("collatz " + shown(take(collatz(6), 100)));
        Generator<Integer> fib = fibonacci();
        take(fib, 5);
        console.log("then " + shown(take(fib, 3)));
        c = new Counter();
        gateA = new CompletableFuture<>();
        gateB = new CompletableFuture<>();
        maybeWord = new CompletableFuture<>();
        Supplier<Generator<Optional<? super Object>>> fn7 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class KCell {
                int value;
            }
            final KCell k = new KCell();
            k.value = 0;
            class AwaitedCell {
                @LateInit CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            c.bump("A", 10000);
                            caseIndex.value = 3;
                            break;
                        case 1:
                            k.value = -1;
                            caseIndex.value = 2;
                            break;
                        case 2:
                            c.bump("A" + k.value, 10000);
                            return DoneResult.get();
                        case 3:
                            try {
                                awaited.value = gateA;
                                caseIndex.value = 4;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 4:
                            try {
                                k.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 2;
                            } catch (RuntimeException ignored2) {
                                caseIndex.value = 1;
                            }
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn7);
        Supplier<Generator<Optional<? super Object>>> fn8 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class KCell {
                int value;
            }
            final KCell k = new KCell();
            k.value = 0;
            class AwaitedCell {
                @LateInit CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            c.bump("B", 10000);
                            caseIndex.value = 3;
                            break;
                        case 1:
                            k.value = -1;
                            caseIndex.value = 2;
                            break;
                        case 2:
                            c.bump("B" + k.value, 10000);
                            maybeWord.complete(null);
                            return DoneResult.get();
                        case 3:
                            try {
                                awaited.value = gateB;
                                caseIndex.value = 4;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored3) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 4:
                            try {
                                k.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 2;
                            } catch (RuntimeException ignored4) {
                                caseIndex.value = 1;
                            }
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn8);
        Supplier<Generator<Optional<? super Object>>> fn9 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                int caseIndexLocal = caseIndex.value;
                caseIndex.value = -1;
                switch (caseIndexLocal) {
                    case 0:
                        console.log("opener: calling complete");
                        gateA.complete(1);
                        gateB.complete(2);
                        console.log("opener: complete returned");
                        return DoneResult.get();
                    default:
                        return DoneResult.get();
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn9);
        Supplier<Generator<Optional<? super Object>>> fn10 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class GotCell {
                @Nullable String value;
            }
            final GotCell got = new GotCell();
            got.value = null;
            class AwaitedCell {
                @LateInit CompletableFuture<@Nullable String> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            try {
                                awaited.value = maybeWord;
                                caseIndex.value = 3;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored5) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 1:
                            got.value = "failed";
                            caseIndex.value = 2;
                            break;
                        case 2:
                            console.log("awaited " + (got.value == null ? "null" : got.value));
                            return DoneResult.get();
                        case 3:
                            try {
                                got.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 2;
                            } catch (RuntimeException ignored6) {
                                caseIndex.value = 1;
                            }
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn10);
    }
}
