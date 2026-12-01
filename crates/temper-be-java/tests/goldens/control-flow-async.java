package async;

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

public final class AsyncGlobal {
    private AsyncGlobal() {}

    static final Console console;

    static {
        console = Core.getConsole(Logger.getLogger("async"));
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndex2Cell {
                int value;
            }
            final CaseIndex2Cell caseIndex2 = new CaseIndex2Cell();
            caseIndex2.value = 0;
            class BCell {
                @Nullable CompletableFuture<String> value;
            }
            final BCell b = new BCell();
            b.value = null;
            class B2Cell {
                @Nullable CompletableFuture<String> value;
            }
            final B2Cell b2 = new B2Cell();
            b2.value = null;
            class B3Cell {
                @Nullable CompletableFuture<String> value;
            }
            final B3Cell b3 = new B3Cell();
            b3.value = null;
            class ACell {
                @Nullable CompletableFuture<Optional<?>> value;
            }
            final ACell a = new ACell();
            a.value = null;
            class B4Cell {
                @Nullable CompletableFuture<Optional<?>> value;
            }
            final B4Cell b4 = new B4Cell();
            b4.value = null;
            class B5Cell {
                @Nullable CompletableFuture<String> value;
            }
            final B5Cell b5 = new B5Cell();
            b5.value = null;
            class TCell {
                String value;
            }
            final TCell t = new TCell();
            t.value = "";
            class Awaited2Cell {
                @Nullable CompletableFuture<String> value;
            }
            final Awaited2Cell awaited2 = new Awaited2Cell();
            awaited2.value = null;
            class T2Cell {
                String value;
            }
            final T2Cell t2 = new T2Cell();
            t2.value = "";
            class Awaited3Cell {
                @Nullable CompletableFuture<String> value;
            }
            final Awaited3Cell awaited3 = new Awaited3Cell();
            awaited3.value = null;
            class T3Cell {
                String value;
            }
            final T3Cell t3 = new T3Cell();
            t3.value = "";
            class Awaited4Cell {
                @Nullable CompletableFuture<String> value;
            }
            final Awaited4Cell awaited4 = new Awaited4Cell();
            awaited4.value = null;
            class T4Cell {
                String value;
            }
            final T4Cell t4 = new T4Cell();
            t4.value = "";
            class Awaited5Cell {
                @Nullable CompletableFuture<String> value;
            }
            final Awaited5Cell awaited5 = new Awaited5Cell();
            awaited5.value = null;
            class Awaited6Cell {
                @Nullable CompletableFuture<Optional<?>> value;
            }
            final Awaited6Cell awaited6 = new Awaited6Cell();
            awaited6.value = null;
            class T5Cell {
                String value;
            }
            final T5Cell t5 = new T5Cell();
            t5.value = "";
            class Awaited7Cell {
                @Nullable CompletableFuture<String> value;
            }
            final Awaited7Cell awaited7 = new Awaited7Cell();
            awaited7.value = null;
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine2 = generator2 -> {
                int caseIndexLocal2 = caseIndex2.value;
                caseIndex2.value = -1;
                switch (caseIndexLocal2) {
                    case 0:
                        b.value = new CompletableFuture<>();
                        b.value.complete("Completed synchronously");
                        awaited2.value = b.value;
                        caseIndex2.value = 1;
                        Core.awakeUpon(awaited2.value, generator2);
                        return new ValueResult<>(Optional.empty());
                    case 1: {
                        t.value = Core.getPromiseResult(awaited2.value);
                        console.log(t.value);
                        b2.value = new CompletableFuture<>();
                        Supplier<Generator<Optional<? super Object>>> fn2 = () -> {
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
                                        b2.value.complete("Completed asynchronously");
                                        return DoneResult.get();
                                    default:
                                        return DoneResult.get();
                                }
                            };
                            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
                        };
                        Core.runAsync(fn2);
                        awaited3.value = b2.value;
                        caseIndex2.value = 2;
                        Core.awakeUpon(awaited3.value, generator2);
                        return new ValueResult<>(Optional.empty());
                    }
                    case 2:
                        t2.value = Core.getPromiseResult(awaited3.value);
                        console.log(t2.value);
                        b3.value = new CompletableFuture<>();
                        b3.value.complete("Worth doing twice");
                        awaited4.value = b3.value;
                        caseIndex2.value = 3;
                        Core.awakeUpon(awaited4.value, generator2);
                        return new ValueResult<>(Optional.empty());
                    case 3:
                        t3.value = Core.getPromiseResult(awaited4.value);
                        console.log(t3.value);
                        awaited5.value = b3.value;
                        caseIndex2.value = 4;
                        Core.awakeUpon(awaited5.value, generator2);
                        return new ValueResult<>(Optional.empty());
                    case 4: {
                        t4.value = Core.getPromiseResult(awaited5.value);
                        console.log(t4.value);
                        a.value = new CompletableFuture<>();
                        b4.value = new CompletableFuture<>();
                        Supplier<Generator<Optional<? super Object>>> fn2 = () -> {
                            class CaseIndexCell {
                                int value;
                            }
                            final CaseIndexCell caseIndex = new CaseIndexCell();
                            caseIndex.value = 0;
                            class AwaitedCell {
                                @Nullable CompletableFuture<Optional<?>> value;
                            }
                            final AwaitedCell awaited = new AwaitedCell();
                            awaited.value = null;
                            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                                int caseIndexLocal = caseIndex.value;
                                caseIndex.value = -1;
                                switch (caseIndexLocal) {
                                    case 0:
                                        awaited.value = b4.value;
                                        caseIndex.value = 1;
                                        Core.awakeUpon(awaited.value, generator);
                                        return new ValueResult<>(Optional.empty());
                                    case 1:
                                        Core.getPromiseResult(awaited.value);
                                        console.log("After");
                                        a.value.complete(Optional.empty());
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
                            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                                int caseIndexLocal = caseIndex.value;
                                caseIndex.value = -1;
                                switch (caseIndexLocal) {
                                    case 0:
                                        console.log("Before");
                                        b4.value.complete(Optional.empty());
                                        return DoneResult.get();
                                    default:
                                        return DoneResult.get();
                                }
                            };
                            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
                        };
                        Core.runAsync(fn3);
                        awaited6.value = a.value;
                        caseIndex2.value = 5;
                        Core.awakeUpon(awaited6.value, generator2);
                        return new ValueResult<>(Optional.empty());
                    }
                    case 5:
                        Core.getPromiseResult(awaited6.value);
                        console.log("What is your favourite colour?");
                        b5.value = new CompletableFuture<>();
                        b5.value.complete("Blue");
                        b5.value.complete("No, yell...");
                        awaited7.value = b5.value;
                        caseIndex2.value = 6;
                        Core.awakeUpon(awaited7.value, generator2);
                        return new ValueResult<>(Optional.empty());
                    case 6:
                        t5.value = Core.getPromiseResult(awaited7.value);
                        console.log(t5.value);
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
