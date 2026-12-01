package host_exceptions_a_panic_in_a_generator_s_step;

import java.util.List;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.IntSupplier;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.BrokenGenerator;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.Nullable;

public final class HostExceptionsAPanicInAGeneratorSStepGlobal {
    private HostExceptionsAPanicInAGeneratorSStepGlobal() {}

    public static int hostFails(int n) throws Oops {
        return HostExceptionsAPanicInAGeneratorSStepConnected.hostFails(n);
    }

    public static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    public static CompletableFuture<Integer> hostBroken() {
        return HostExceptionsAPanicInAGeneratorSStepConnected.hostBroken();
    }

    static Generator<Integer> generated(Supplier<Generator<Integer>> make) {
        return make.get();
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("host_exceptions_a_panic_in_a_generator_s_step"));
        console.log("before");
        Supplier<Generator<Integer>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class LsCell {
                @Nullable List<Integer> value;
            }
            final LsCell ls = new LsCell();
            ls.value = null;
            class CaughtCell {
                @Nullable Oops value;
            }
            final CaughtCell caught = new CaughtCell();
            caught.value = null;
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            ls.value = List.<Integer>of(1);
                            caseIndex.value = 4;
                            break;
                        case 1:
                            throw Core.withCause(new BrokenGenerator(), caught.value);
                        case 2:
                            caseIndex.value = 3;
                            return new ValueResult<>(-1);
                        case 3:
                            try {
                                throw new Oops();
                            } catch (Oops failure) {
                                caught.value = failure;
                                caseIndex.value = 1;
                                continue;
                            }
                        case 4:
                            caseIndex.value = 5;
                            return new ValueResult<>(Core.listGet(ls.value, 0));
                        case 5:
                            caseIndex.value = 6;
                            return new ValueResult<>(Core.listGet(ls.value, 5));
                        case 6:
                            try {
                                throw new Oops();
                            } catch (Oops ignored) {
                                caseIndex.value = 2;
                                continue;
                            }
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Generator<Integer> outOfBounds = generated(fn);
        try {
            outOfBounds.get();
        } catch (BrokenGenerator ignored2) {
        }
        @Nullable Result<Integer> r;
        try {
            r = outOfBounds.get();
        } catch (BrokenGenerator e) {
            console.log("caught " + e.getMessage());
            r = null;
        }
        console.log("after " + (r == null));
    }
}
