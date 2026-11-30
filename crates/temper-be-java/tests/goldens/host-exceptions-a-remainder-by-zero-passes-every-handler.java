package host_exceptions_a_remainder_by_zero_passes_every_handler;

import java.util.concurrent.CompletableFuture;
import java.util.function.IntSupplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class HostExceptionsARemainderByZeroPassesEveryHandlerGlobal {
    private HostExceptionsARemainderByZeroPassesEveryHandlerGlobal() {}

    public static int hostFails(int n) throws Oops {
        return HostExceptionsARemainderByZeroPassesEveryHandlerConnected.hostFails(n);
    }

    public static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    public static CompletableFuture<Integer> hostBroken() {
        return HostExceptionsARemainderByZeroPassesEveryHandlerConnected.hostBroken();
    }

    static int remainder(int n) throws Oops {
        if (n < 0) {
            throw new Oops();
        }
        return Core.mod(10, n);
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("host_exceptions_a_remainder_by_zero_passes_every_handler"));
        console.log("before");
        int m;
        try {
            m = remainder(0);
        } catch (Oops e) {
            console.log("caught " + e.getMessage());
            m = -1;
        }
        console.log("after " + m);
    }
}
