package error_generators;

import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.BrokenGenerator;
import temper.core.BrokenPromise;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.Nullable;

public final class ErrorGeneratorsGlobal {
    private ErrorGeneratorsGlobal() {}

    static final Console console;
    static final CompletableFuture<Integer> ready;

    static <T> Generator<T> generated(Supplier<Generator<T>> make) {
        return make.get();
    }

    static <T> Generator<T> safely(Supplier<Generator<T>> make) {
        return make.get();
    }

    static String why(RuntimeException e) {
        String mine = e instanceof TooBig ? "too big " + ((TooBig) e).n : e.getMessage();
        @Nullable RuntimeException cause = Core.errorCause(e);
        if (cause == null) {
            return mine;
        } else {
            return mine + ": " + why(cause);
        }
    }

    static String take(Generator<Integer> g, int n) {
        List<String> taken = new ArrayList<>();
        while (taken.size() < n) {
            Result<Integer> r;
            boolean failed = false;
            @Nullable BrokenGenerator caught = null;
            @Nullable Result<Integer> held = null;
            try {
                held = g.get();
            } catch (BrokenGenerator failure) {
                caught = failure;
                failed = true;
            }
            if (failed) {
                BrokenGenerator e = caught;
                return Core.listJoinObj(taken, " ", s -> s) + " " + why(e);
            } else {
                r = held;
            }
            if (r instanceof ValueResult) {
                taken.add(Integer.toString(((ValueResult<Integer>) r).value));
            } else {
                taken.add("done");
                break;
            }
        }
        return Core.listJoinObj(taken, " ", s2 -> s2);
    }

    static Generator<Integer> upTo(int limit) {
        Supplier<Generator<Integer>> fn = () -> {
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
            class CaughtCell {
                @Nullable TooBig value;
            }
            final CaughtCell caught = new CaughtCell();
            caught.value = null;
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            i.value = 1;
                            caseIndex.value = 2;
                            break;
                        case 1:
                            throw Core.withCause(new BrokenGenerator(), caught.value);
                        case 2:
                            try {
                                if (i.value > limit) {
                                    throw new TooBig(i.value);
                                }
                            } catch (TooBig failure) {
                                caught.value = failure;
                                caseIndex.value = 1;
                                continue;
                            }
                            caseIndex.value = 3;
                            return new ValueResult<>(i.value);
                        case 3:
                            i.value = i.value + 1;
                            caseIndex.value = 2;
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

    static int checked(int n, int limit) throws TooBig {
        if (n > limit) {
            throw new TooBig(n);
        }
        return n;
    }

    static Generator<Integer> squares(int limit) {
        Supplier<Generator<Integer>> fn = () -> {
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
            class CaughtCell {
                @Nullable TooBig value;
            }
            final CaughtCell caught = new CaughtCell();
            caught.value = null;
            class TCell {
                int value;
            }
            final TCell t = new TCell();
            t.value = 0;
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0: {
                            caseIndex.value = 2;
                            int t2;
                            try {
                                t2 = checked(50, limit);
                            } catch (TooBig ignored) {
                                t2 = 0;
                            }
                            return new ValueResult<>(t2);
                        }
                        case 1:
                            throw Core.withCause(new BrokenGenerator(), caught.value);
                        case 2:
                            i.value = 1;
                            caseIndex.value = 3;
                            break;
                        case 3:
                            try {
                                t.value = checked(i.value * i.value, limit);
                            } catch (TooBig failure) {
                                caught.value = failure;
                                caseIndex.value = 1;
                                continue;
                            }
                            caseIndex.value = 4;
                            return new ValueResult<>(t.value);
                        case 4:
                            i.value = i.value + 1;
                            caseIndex.value = 3;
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

    static Generator<Integer> count(int n) {
        Supplier<Generator<Integer>> fn = () -> {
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
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            i.value = 1;
                            caseIndex.value = 1;
                            break;
                        case 1:
                            if (i.value <= n) {
                                caseIndex.value = 2;
                            } else {
                                caseIndex.value = -1;
                            }
                            break;
                        case 2:
                            caseIndex.value = 3;
                            return new ValueResult<>(i.value);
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
        return safely(fn);
    }

    static String shown(Result<Integer> r) {
        if (r instanceof ValueResult) {
            return Integer.toString(((ValueResult<Integer>) r).value);
        } else {
            return "done";
        }
    }

    static String firstTwo(Generator<Integer> g) {
        String a = shown(g.get());
        String b;
        try {
            b = shown(g.get());
        } catch (BrokenGenerator ignored) {
            b = "failed";
        }
        return a + " " + b;
    }

    static Generator<Integer> doubled(Generator<Integer> inner) {
        Supplier<Generator<Integer>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class RCell {
                @Nullable Result<Integer> value;
            }
            final RCell r = new RCell();
            r.value = null;
            class CaughtCell {
                @Nullable BrokenGenerator value;
            }
            final CaughtCell caught = new CaughtCell();
            caught.value = null;
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            caseIndex.value = 2;
                            break;
                        case 1:
                            throw Core.withCause(new BrokenGenerator(), caught.value);
                        case 2:
                            try {
                                r.value = inner.get();
                                if (r.value instanceof ValueResult) {
                                    caseIndex.value = 3;
                                } else {
                                    caseIndex.value = -1;
                                }
                            } catch (BrokenGenerator failure) {
                                caught.value = failure;
                                caseIndex.value = 1;
                                continue;
                            }
                            break;
                        case 3:
                            caseIndex.value = 2;
                            return new ValueResult<>(((ValueResult<Integer>) r.value).value * 2);
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        return generated(fn);
    }

    static int tooBig(int n) throws TooBig {
        throw new TooBig(n);
    }

    static {
        console = Core.getConsole(Logger.getLogger("error_generators"));
        console.log(take(upTo(3), 9));
        Generator<Integer> one = upTo(1);
        console.log(take(one, 9));
        console.log(take(one, 9));
        console.log(take(squares(10), 9));
        console.log(take(count(2), 9));
        Supplier<Generator<Integer>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                int caseIndexLocal = caseIndex.value;
                caseIndex.value = -1;
                switch (caseIndexLocal) {
                    case 0:
                        caseIndex.value = -1;
                        return new ValueResult<>(5);
                    default:
                        return DoneResult.get();
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        console.log(take(generated(fn), 9));
        console.log(firstTwo(count(1)));
        console.log(take(doubled(upTo(2)), 9));
        console.log(take(doubled(count(2)), 9));
        ready = new CompletableFuture<>();
        Supplier<Generator<Optional<? super Object>>> fn2 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class E2Cell {
                @Nullable Late value;
            }
            final E2Cell e2 = new E2Cell();
            e2.value = null;
            class ECell {
                @Nullable TooBig value;
            }
            final ECell e = new ECell();
            e.value = null;
            class AwaitedCell {
                @Nullable CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            awaited.value = null;
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            try {
                                tooBig(16);
                            } catch (TooBig failure) {
                                e.value = failure;
                                caseIndex.value = 2;
                                continue;
                            }
                            caseIndex.value = -1;
                            break;
                        case 1:
                            console.log("awaited: " + why(e2.value));
                            caseIndex.value = -1;
                            break;
                        case 2:
                            awaited.value = ready;
                            caseIndex.value = 4;
                            Core.awakeUpon(awaited.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 3:
                            try {
                                throw Core.withCause(new Late(), e.value);
                            } catch (Late failure) {
                                e2.value = failure;
                                caseIndex.value = 1;
                                continue;
                            }
                        case 4:
                            try {
                                Core.getPromiseResult(awaited.value);
                            } catch (BrokenPromise ignored) {
                                caseIndex.value = 3;
                                continue;
                            }
                            caseIndex.value = 3;
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn2);
        ready.complete(1);
    }
}
