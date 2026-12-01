package host_exceptions_a_generator_s_step;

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

public final class HostExceptionsAGeneratorSStepGlobal {
    private HostExceptionsAGeneratorSStepGlobal() {}

    public static int hostFails(int n) throws Oops {
        return HostExceptionsAGeneratorSStepConnected.hostFails(n);
    }

    public static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    public static CompletableFuture<Integer> hostBroken() {
        return HostExceptionsAGeneratorSStepConnected.hostBroken();
    }

    static Generator<Integer> generated(Supplier<Generator<Integer>> make) {
        return make.get();
    }

    static Generator<Integer> steps(boolean host) {
        Supplier<Generator<Integer>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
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
                            caseIndex.value = 4;
                            return new ValueResult<>(0);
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
                            try {
                                if (host) {
                                    hostFails(1);
                                }
                            } catch (Oops ignored) {
                                caseIndex.value = 2;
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
        return generated(fn);
    }

    static String stepped(Generator<Integer> g) {
        try {
            g.get();
        } catch (BrokenGenerator ignored) {
        }
        boolean failed = false;
        @Nullable BrokenGenerator caught = null;
        try {
            g.get();
        } catch (BrokenGenerator failure) {
            caught = failure;
            failed = true;
        }
        if (failed) {
            {
                BrokenGenerator e = caught;
                String t = e.getMessage() + ", caused by an Oops: ";
                @Nullable RuntimeException it = Core.errorCause(e);
                return t + (it != null && it instanceof Oops);
            }
        }
        return "no error";
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("host_exceptions_a_generator_s_step"));
        console.log("before");
        console.log(stepped(steps(false)));
        console.log(stepped(steps(true)));
    }
}
