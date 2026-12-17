package host_error_tests;

import java.util.List;
import java.util.function.Function;
import java.util.function.IntSupplier;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.BrokenGenerator;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.CoreException;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.LateInit;
import temper.core.Nullable;
import temper.core.ParseError;
import temper.std.testing.PanicBlock;
import temper.std.testing.Test;

public final class HostErrorTestsTest {
    static final Console console;

    static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    static int parsed(String text) throws ParseError {
        int n = Core.stringToInt(text);
        int h;
        try {
            h = HostErrorTestsGlobal.hostFails(1);
        } catch (Oops failure) {
            throw new AssertionError("panic", failure);
        }
        return n + h;
    }

    static int checked(int n) throws Oops {
        if (n > 1) {
            throw new Oops();
        }
        return n;
    }

    static String counted(List<String> texts) {
        List<Integer> counts;
        try {
            counts = Core.listMapObjToInt(texts, t -> checked(Core.stringToInt(t)));
        } catch (OopsException | CoreException ignored) {
            counts = List.<Integer>of();
        }
        return "[" + Core.listJoinInt(counts, ",", n -> Integer.toString(n)) + "]";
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
                @LateInit Oops value;
            }
            final CaughtCell caught = new CaughtCell();
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            caseIndex.value = 4;
                            return new ValueResult<>(0);
                        case 1:
                            throw Core.withCause(new BrokenGenerator(), Core.requireNonNull(caught.value));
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
                                    HostErrorTestsGlobal.hostFails(1);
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
                BrokenGenerator e = Core.requireNonNull(caught);
                String t = Core.errorMessage(e) + ", caused by an Oops: ";
                @Nullable RuntimeException it = Core.errorCause(e);
                return t + (it != null && it instanceof Oops);
            }
        }
        return "no error";
    }

    static {
        HostErrorTestsGlobal.initStatics();
        console = Core.getConsole(Logger.getLogger("host_error_tests"));
    }

    @org.junit.jupiter.api.Test
    public void hostErrorsArePanics() {
        Test test = new Test();
        Throwable failure = null;
        try {
            PanicBlock fn = () -> {
                int r;
                try {
                    r = HostErrorTestsGlobal.hostFails(1);
                } catch (Oops ignored) {
                    r = -1;
                }
                test.assert_(r != -1, () -> "expected r != -1");
            };
            test.assertPanics(fn, "host error 1");
            PanicBlock fn3 = () -> {
                int r;
                try {
                    r = HostErrorTestsGlobal.hostFails(2);
                } catch (Oops ignored2) {
                    r = -1;
                }
                test.assert_(r != -1, () -> "expected r != -1");
            };
            test.assertPanics(fn3, "host error 2");
            PanicBlock fn4 = () -> {
                int r;
                try {
                    r = HostErrorTestsGlobal.hostFails(3);
                } catch (Oops ignored3) {
                    r = -1;
                }
                test.assert_(r != -1, () -> "expected r != -1");
            };
            test.assertPanics(fn4, "host error 3");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void hostTestFailureIsNoPanic() {
        Test test = new Test();
        Throwable failure = null;
        try {
            test.assertPanics(() -> HostErrorTestsGlobal.hostFailsTest());
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void declaredTypeHandler() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int h = specific(() -> HostErrorTestsGlobal.hostFails(1));
            test.assert_(h != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void parseErrorHandler() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int v;
            try {
                v = parsed("1");
            } catch (ParseError ignored) {
                v = -1;
            }
            test.assert_(v != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void severalLibrariesHandler() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int j;
            try {
                j = Core.stringToInt("2") + HostErrorTestsGlobal.hostFails(1);
            } catch (CoreException | OopsException e) {
                console.log("caught " + Core.errorMessage(e));
                j = -1;
            }
            test.assert_(j != -1, () -> "caught");
        } catch (Throwable e2) {
            failure = e2;
            throw e2;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void genericCallHandler() {
        Test test = new Test();
        Throwable failure = null;
        try {
            String all = counted(List.<String>of("0", "1")) + " " + counted(List.<String>of("0", "x")) + " " + counted(List.<String>of("0", "9"));
            test.assert_(all.equals("[0,1] [] []"), () -> all);
            List<Integer> h;
            try {
                h = Core.listMapObjToInt(List.<String>of("0"), t -> Core.stringToInt(t) + HostErrorTestsGlobal.hostFails(1));
            } catch (OopsException | CoreException ignored) {
                h = List.<Integer>of(-1);
            }
            test.assert_(Core.listGet(h, 0) != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void generatorStep() {
        Test test = new Test();
        Throwable failure = null;
        try {
            String ours = stepped(steps(false));
            String want = "broken generator, caused by an Oops: true";
            test.assert_(ours.equals(want), () -> ours);
            String theirs = stepped(steps(true));
            test.assert_(theirs.equals(""), () -> "caught: " + theirs);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }
}
