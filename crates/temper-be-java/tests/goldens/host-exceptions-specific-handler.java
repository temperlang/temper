package host_exceptions_specific_handler;

import java.util.concurrent.CompletableFuture;
import java.util.function.IntSupplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class HostExceptionsSpecificHandlerGlobal {
    private HostExceptionsSpecificHandlerGlobal() {}

    public static int hostFails(int n) throws Oops {
        return HostExceptionsSpecificHandlerConnected.hostFails(n);
    }

    public static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    public static CompletableFuture<Integer> hostBroken() {
        return HostExceptionsSpecificHandlerConnected.hostBroken();
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("host_exceptions_specific_handler"));
        console.log("before");
        int h = specific(() -> hostFails(1));
        console.log("after " + h);
    }
}
