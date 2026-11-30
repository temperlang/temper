package host_exceptions_division_by_zero_passes_every_handler;

import java.util.concurrent.CompletableFuture;
import java.util.function.IntSupplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class HostExceptionsDivisionByZeroPassesEveryHandlerGlobal {
    private HostExceptionsDivisionByZeroPassesEveryHandlerGlobal() {}

    public static int hostFails(int n) throws Oops {
        return HostExceptionsDivisionByZeroPassesEveryHandlerConnected.hostFails(n);
    }

    public static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    public static CompletableFuture<Integer> hostBroken() {
        return HostExceptionsDivisionByZeroPassesEveryHandlerConnected.hostBroken();
    }

    static int divided(int n) throws Oops {
        if (n < 0) {
            throw new Oops();
        }
        return Core.div(10, n);
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("host_exceptions_division_by_zero_passes_every_handler"));
        console.log("before");
        int d;
        try {
            d = divided(0);
        } catch (Oops ignored) {
            d = -1;
        }
        console.log("after " + d);
    }
}
