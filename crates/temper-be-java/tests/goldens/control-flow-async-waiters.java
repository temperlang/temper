package async_waiters;

import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.Nullable;

public final class AsyncWaitersGlobal {
    private AsyncWaitersGlobal() {}

    static final Console console;

    static {
        console = Core.getConsole(Logger.getLogger("async_waiters"));
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndex2Cell {
                int value;
            }
            final CaseIndex2Cell caseIndex2 = new CaseIndex2Cell();
            caseIndex2.value = 0;
            class BCell {
                @Nullable CompletableFuture<Integer> value;
            }
            final BCell b = new BCell();
            b.value = null;
            class FirstDoneCell {
                @Nullable CompletableFuture<Integer> value;
            }
            final FirstDoneCell firstDone = new FirstDoneCell();
            firstDone.value = null;
            class SecondDoneCell {
                @Nullable CompletableFuture<Integer> value;
            }
            final SecondDoneCell secondDone = new SecondDoneCell();
            secondDone.value = null;
            class FirstCell {
                int value;
            }
            final FirstCell first = new FirstCell();
            first.value = 0;
            class SecondCell {
                int value;
            }
            final SecondCell second = new SecondCell();
            second.value = 0;
            class Awaited2Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited2Cell awaited2 = new Awaited2Cell();
            awaited2.value = null;
            class Awaited3Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited3Cell awaited3 = new Awaited3Cell();
            awaited3.value = null;
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine2 = generator2 -> {
                int caseIndexLocal2 = caseIndex2.value;
                caseIndex2.value = -1;
                switch (caseIndexLocal2) {
                    case 0: {
                        b.value = new CompletableFuture<>();
                        firstDone.value = new CompletableFuture<>();
                        secondDone.value = new CompletableFuture<>();
                        Supplier<Generator<Optional<? super Object>>> fn2 = () -> {
                            class CaseIndexCell {
                                int value;
                            }
                            final CaseIndexCell caseIndex = new CaseIndexCell();
                            caseIndex.value = 0;
                            class VCell {
                                int value;
                            }
                            final VCell v = new VCell();
                            v.value = 0;
                            class AwaitedCell {
                                @Nullable CompletableFuture<Integer> value;
                            }
                            final AwaitedCell awaited = new AwaitedCell();
                            awaited.value = null;
                            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                                int caseIndexLocal = caseIndex.value;
                                caseIndex.value = -1;
                                switch (caseIndexLocal) {
                                    case 0:
                                        awaited.value = b.value;
                                        caseIndex.value = 1;
                                        Core.awakeUpon(awaited.value, generator);
                                        return new ValueResult<>(Optional.empty());
                                    case 1:
                                        v.value = Core.getPromiseResult(awaited.value);
                                        firstDone.value.complete(v.value);
                                        return DoneResult.get();
                                    default:
                                        return DoneResult.get();
                                }
                            };
                            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
                        };
                        Core.runAsync(fn2);
                        Supplier<Generator<Optional<? super Object>>> fn3 = () -> {
                            class CaseIndexCell {
                                int value;
                            }
                            final CaseIndexCell caseIndex = new CaseIndexCell();
                            caseIndex.value = 0;
                            class VCell {
                                int value;
                            }
                            final VCell v = new VCell();
                            v.value = 0;
                            class AwaitedCell {
                                @Nullable CompletableFuture<Integer> value;
                            }
                            final AwaitedCell awaited = new AwaitedCell();
                            awaited.value = null;
                            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                                int caseIndexLocal = caseIndex.value;
                                caseIndex.value = -1;
                                switch (caseIndexLocal) {
                                    case 0:
                                        awaited.value = b.value;
                                        caseIndex.value = 1;
                                        Core.awakeUpon(awaited.value, generator);
                                        return new ValueResult<>(Optional.empty());
                                    case 1:
                                        v.value = Core.getPromiseResult(awaited.value);
                                        secondDone.value.complete(v.value);
                                        return DoneResult.get();
                                    default:
                                        return DoneResult.get();
                                }
                            };
                            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
                        };
                        Core.runAsync(fn3);
                        Supplier<Generator<Optional<? super Object>>> fn4 = () -> {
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
                                        b.value.complete(7);
                                        return DoneResult.get();
                                    default:
                                        return DoneResult.get();
                                }
                            };
                            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
                        };
                        Core.runAsync(fn4);
                        awaited2.value = firstDone.value;
                        caseIndex2.value = 1;
                        Core.awakeUpon(awaited2.value, generator2);
                        return new ValueResult<>(Optional.empty());
                    }
                    case 1:
                        first.value = Core.getPromiseResult(awaited2.value);
                        awaited3.value = secondDone.value;
                        caseIndex2.value = 2;
                        Core.awakeUpon(awaited3.value, generator2);
                        return new ValueResult<>(Optional.empty());
                    case 2:
                        second.value = Core.getPromiseResult(awaited3.value);
                        console.log("after complete: first got " + first.value + ", second got " + second.value);
                        return DoneResult.get();
                    default:
                        return DoneResult.get();
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine2::apply);
        };
        Core.runAsync(fn);
    }
}
