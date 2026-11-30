package host_exceptions_several_libraries_handler;

import count_errors.CountErrorsGlobal;
import count_errors.CountException;
import java.util.concurrent.CompletableFuture;
import java.util.function.IntSupplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class HostExceptionsSeveralLibrariesHandlerGlobal {
    private HostExceptionsSeveralLibrariesHandlerGlobal() {}

    public static int hostFails(int n) throws Oops {
        return HostExceptionsSeveralLibrariesHandlerConnected.hostFails(n);
    }

    public static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    public static CompletableFuture<Integer> hostBroken() {
        return HostExceptionsSeveralLibrariesHandlerConnected.hostBroken();
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("host_exceptions_several_libraries_handler"));
        console.log("before");
        int j;
        try {
            j = CountErrorsGlobal.parseCount("two") + hostFails(1);
        } catch (CountException | OopsException e) {
            console.log("caught " + e.getMessage());
            j = -1;
        }
        console.log("after " + j);
    }
}
