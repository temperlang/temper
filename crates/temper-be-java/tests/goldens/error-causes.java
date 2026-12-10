package error_causes;

import java.util.List;
import java.util.function.Function;
import java.util.function.IntSupplier;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.Nullable;

public final class ErrorCausesGlobal {
    private ErrorCausesGlobal() {}

    static final Console console;
    static First kept;
    static final First fresh;

    public static int lookup(String key) throws NotFound {
        if (key.equals("a")) {
            return 1;
        }
        throw new NotFound(key);
    }

    public static int wrapLookup(String name) throws Wrapped {
        try {
            return lookup(name);
        } catch (NotFound failure) {
            throw Core.withCause(new Wrapped("outer", new Wrapped("inner", null)), failure);
        }
    }

    public static int retried(String name, int n) throws Retry {
        try {
            return lookup(name);
        } catch (NotFound failure) {
            if (n > 1) {
                throw Core.withCause(new Retry(name, n), failure);
            }
            throw Core.withCause(new Retry(name), failure);
        }
    }

    static String firstCause(String name) {
        try {
            return Integer.toString(wrapLookup(name));
        } catch (Wrapped e) {
            @Nullable Wrapped first = e.first;
            String inner = first != null && Core.errorCause(first) == null ? "none" : "some";
            String t = e.label + " ";
            @Nullable RuntimeException subject2 = Core.errorCause(e);
            @Nullable String subject = subject2 == null ? null : subject2.getMessage();
            String t2 = t + (subject == null ? "none" : subject) + ", ";
            @Nullable String subject3 = first == null ? null : first.label;
            return t2 + (subject3 == null ? "-" : subject3) + " " + inner;
        }
    }

    static String retryCause(String name, int n) {
        try {
            return Integer.toString(retried(name, n));
        } catch (Retry e) {
            String t = e.reason + " " + e.tries + " ";
            @Nullable RuntimeException subject2 = Core.errorCause(e);
            @Nullable String subject = subject2 == null ? null : subject2.getMessage();
            return t + (subject == null ? "none" : subject);
        }
    }

    static int first(int n) throws First {
        throw new First(n);
    }

    static int second() throws Second {
        throw new Second();
    }

    static int again() throws First {
        try {
            return first(1);
        } catch (First e) {
            throw e;
        }
    }

    static int wrapped() throws ErrorCausesException {
        try {
            return first(2);
        } catch (First e) {
            throw Core.withCause(new Second(), e);
        }
    }

    static int called() throws Second {
        try {
            return first(3);
        } catch (First ignored) {
            return second();
        }
    }

    static int twice() throws ErrorCausesException {
        try {
            return wrapped();
        } catch (ErrorCausesException e) {
            throw e;
        }
    }

    static int rewrapped() throws ErrorCausesException {
        try {
            return wrapped();
        } catch (ErrorCausesException e) {
            throw Core.withCause(new First(4), e);
        }
    }

    static int thrownBefore() throws First {
        try {
            return first(6);
        } catch (First ignored) {
            throw kept;
        }
    }

    static int madeBefore(int n) throws First {
        try {
            return first(n);
        } catch (First ignored) {
            throw fresh;
        }
    }

    static String chain(RuntimeException e) {
        @Nullable RuntimeException c = Core.errorCause(e);
        if (c == null) {
            return e.getMessage();
        } else {
            return e.getMessage() + " <- " + chain(c);
        }
    }

    static int report(String name, RuntimeException e) {
        console.log(name + ": " + chain(e));
        return 0;
    }

    static int looped(List<Integer> ns) throws ErrorCausesException {
        try {
            return first(10);
        } catch (First e) {
            {
                int length = ns.size();
                int i = 0;
                while (i < length) {
                    int n = Core.listGet(ns, i);
                    i = i + 1;
                    if (n > 12) {
                        throw Core.withCause(new First(n), e);
                    }
                }
            }
            return 0;
        }
    }

    static int nested() throws ErrorCausesException {
        try {
            return first(11);
        } catch (First ignored) {
            try {
                return second();
            } catch (Second f) {
                throw Core.withCause(new First(12), f);
            }
        }
    }

    static int after() throws ErrorCausesException {
        try {
            return first(13);
        } catch (First e) {
            try {
                second();
            } catch (Second ignored) {
            }
            throw Core.withCause(new Second(), e);
        }
    }

    static int calling(IntSupplier f) throws Second {
        return f.getAsInt();
    }

    static int literal() throws ErrorCausesException {
        try {
            return first(14);
        } catch (First ignored) {
            IntSupplier fn = () -> {
                throw new Second();
            };
            return calling(fn);
        }
    }

    static Generator<Integer> made(Supplier<Generator<Integer>> make) {
        return make.get();
    }

    static {
        console = Core.getConsole(Logger.getLogger("error_causes"));
        console.log(firstCause("x"));
        console.log(retryCause("y", 1) + "; " + retryCause("z", 3));
        kept = new First(0);
        try {
            first(5);
        } catch (First e) {
            kept = e;
        }
        fresh = new First(7);
        try {
            again();
        } catch (First e2) {
            report("again", e2);
        }
        try {
            wrapped();
        } catch (ErrorCausesException e3) {
            report("wrapped", e3);
        }
        try {
            called();
        } catch (Second e4) {
            report("called", e4);
        }
        try {
            twice();
        } catch (ErrorCausesException e5) {
            report("twice", e5);
        }
        try {
            rewrapped();
        } catch (ErrorCausesException e6) {
            report("rewrapped", e6);
        }
        try {
            thrownBefore();
        } catch (First e7) {
            report("thrown before", e7);
        }
        try {
            madeBefore(8);
        } catch (First e8) {
            report("made before", e8);
        }
        try {
            madeBefore(9);
        } catch (First e9) {
            report("made before", e9);
        }
        try {
            looped(List.<Integer>of(15));
        } catch (ErrorCausesException e10) {
            report("looped", e10);
        }
        try {
            nested();
        } catch (ErrorCausesException e11) {
            report("nested", e11);
        }
        try {
            after();
        } catch (ErrorCausesException e12) {
            report("after", e12);
        }
        try {
            literal();
        } catch (ErrorCausesException e13) {
            report("literal", e13);
        }
        Supplier<Generator<Integer>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class E15Cell {
                @Nullable Second value;
            }
            final E15Cell e15 = new E15Cell();
            e15.value = null;
            class E14Cell {
                @Nullable First value;
            }
            final E14Cell e14 = new E14Cell();
            e14.value = null;
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            try {
                                first(17);
                            } catch (First failure) {
                                e14.value = failure;
                                caseIndex.value = 2;
                                continue;
                            }
                            caseIndex.value = -1;
                            break;
                        case 1:
                            report("yielded", e15.value);
                            caseIndex.value = -1;
                            break;
                        case 2:
                            caseIndex.value = 3;
                            return new ValueResult<>(1);
                        case 3:
                            try {
                                throw Core.withCause(new Second(), e14.value);
                            } catch (Second failure) {
                                e15.value = failure;
                                caseIndex.value = 1;
                                continue;
                            }
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Generator<Integer> g = made(fn);
        g.get();
        g.get();
    }
}
