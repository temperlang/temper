package host_exceptions_a_panic_passes_a_generic_call_s_handler_of_several_libraries;

import count_errors.CountErrorsGlobal;
import count_errors.CountException;
import java.util.List;
import java.util.concurrent.CompletableFuture;
import java.util.function.IntSupplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesGlobal {
    private HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesGlobal() {}

    public static int hostFails(int n) throws Oops {
        return HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesConnected.hostFails(n);
    }

    public static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    public static CompletableFuture<Integer> hostBroken() {
        return HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesConnected.hostBroken();
    }

    static int divided(int n) throws Oops {
        if (n < 0) {
            throw new Oops();
        }
        return Core.div(10, n);
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("host_exceptions_a_panic_passes_a_generic_call_s_handler_of_several_libraries"));
        console.log("before");
        List<Integer> d;
        try {
            d = Core.listMapObjToInt(List.<String>of("zero"), t -> divided(CountErrorsGlobal.parseCount(t)));
        } catch (OopsException | CountException ignored) {
            d = List.<Integer>of(-1);
        }
        console.log("after " + Core.listGet(d, 0));
    }
}
