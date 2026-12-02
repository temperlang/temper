package error_causes;

import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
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
    }
}
