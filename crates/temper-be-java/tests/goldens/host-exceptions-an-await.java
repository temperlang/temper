package host_exceptions_an_await;

import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.IntSupplier;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.BrokenPromise;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.Nullable;

public final class HostExceptionsAnAwaitGlobal {
    private HostExceptionsAnAwaitGlobal() {}

    static final Console console;

    public static int hostFails(int n) throws Oops {
        return HostExceptionsAnAwaitConnected.hostFails(n);
    }

    public static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    public static CompletableFuture<Integer> hostBroken() {
        return HostExceptionsAnAwaitConnected.hostBroken();
    }

    static String caused(RuntimeException e) {
        {
            @Nullable RuntimeException subject2 = Core.errorCause(e);
            @Nullable String subject = subject2 == null ? null : subject2.getMessage();
            if (subject == null) {
                return "nothing";
            } else {
                return subject;
            }
        }
    }

    static {
        console = Core.getConsole(Logger.getLogger("host_exceptions_an_await"));
        console.log("before");
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class PCell {
                @Nullable CompletableFuture<Integer> value;
            }
            final PCell p = new PCell();
            p.value = null;
            class FirstCell {
                int value;
            }
            final FirstCell first = new FirstCell();
            first.value = 0;
            class AgainCell {
                int value;
            }
            final AgainCell again = new AgainCell();
            again.value = 0;
            class OursCell {
                @Nullable CompletableFuture<Integer> value;
            }
            final OursCell ours = new OursCell();
            ours.value = null;
            class OCell {
                int value;
            }
            final OCell o = new OCell();
            o.value = 0;
            class MCell {
                int value;
            }
            final MCell m = new MCell();
            m.value = 0;
            class ECell {
                @Nullable BrokenPromise value;
            }
            final ECell e = new ECell();
            e.value = null;
            class AwaitedCell {
                @Nullable CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            awaited.value = null;
            class E2Cell {
                @Nullable BrokenPromise value;
            }
            final E2Cell e2 = new E2Cell();
            e2.value = null;
            class Awaited2Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited2Cell awaited2 = new Awaited2Cell();
            awaited2.value = null;
            class E3Cell {
                @Nullable BrokenPromise value;
            }
            final E3Cell e3 = new E3Cell();
            e3.value = null;
            class Awaited3Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited3Cell awaited3 = new Awaited3Cell();
            awaited3.value = null;
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            p.value = hostBroken();
                            caseIndex.value = 3;
                            break;
                        case 1:
                            console.log("first caused by " + caused(e.value));
                            first.value = -1;
                            caseIndex.value = 2;
                            break;
                        case 2:
                            awaited2.value = p.value;
                            caseIndex.value = 7;
                            Core.awakeUpon(awaited2.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 3:
                            awaited.value = p.value;
                            caseIndex.value = 4;
                            Core.awakeUpon(awaited.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 4:
                            try {
                                first.value = Core.getPromiseResult(awaited.value);
                            } catch (BrokenPromise failure) {
                                e.value = failure;
                                caseIndex.value = 1;
                                continue;
                            }
                            caseIndex.value = 2;
                            break;
                        case 5:
                            console.log("again caused by " + caused(e2.value));
                            again.value = -2;
                            caseIndex.value = 6;
                            break;
                        case 6:
                            console.log("after " + first.value + " " + again.value);
                            ours.value = new CompletableFuture<>();
                            ours.value.completeExceptionally(new BrokenPromise());
                            caseIndex.value = 10;
                            break;
                        case 7:
                            try {
                                again.value = Core.getPromiseResult(awaited2.value);
                            } catch (BrokenPromise failure) {
                                e2.value = failure;
                                caseIndex.value = 5;
                                continue;
                            }
                            caseIndex.value = 6;
                            break;
                        case 8:
                            console.log("ours caused by " + caused(e3.value));
                            o.value = -3;
                            caseIndex.value = 9;
                            break;
                        case 9:
                            console.log("after " + o.value);
                            try {
                                m.value = hostFails(1);
                            } catch (Oops ignored) {
                                m.value = -4;
                            }
                            console.log("after " + m.value);
                            return DoneResult.get();
                        case 10:
                            awaited3.value = ours.value;
                            caseIndex.value = 11;
                            Core.awakeUpon(awaited3.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 11:
                            try {
                                o.value = Core.getPromiseResult(awaited3.value);
                            } catch (BrokenPromise failure) {
                                e3.value = failure;
                                caseIndex.value = 8;
                                continue;
                            }
                            caseIndex.value = 9;
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
    }
}
