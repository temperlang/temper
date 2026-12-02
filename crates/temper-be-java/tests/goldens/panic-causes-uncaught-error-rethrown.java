package panic_causes_uncaught_error_rethrown;

import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class PanicCausesUncaughtErrorRethrownGlobal {
    private PanicCausesUncaughtErrorRethrownGlobal() {}

    static int positive(int n) throws NotPositive {
        if (n <= 0) {
            throw new NotPositive(n);
        }
        return n;
    }

    static int zero() throws NotPositive {
        throw new NotPositive(0);
    }

    static int again(int n) throws NotPositive {
        try {
            return positive(n);
        } catch (NotPositive e) {
            try {
                return zero();
            } catch (NotPositive ignored) {
                throw e;
            }
        }
    }

    static int twice(int n) throws NotPositive {
        try {
            return again(n);
        } catch (NotPositive e) {
            throw e;
        }
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("panic_causes_uncaught_error_rethrown"));
        console.log("before");
        twice(-1);
        console.log("after");
    }
}
