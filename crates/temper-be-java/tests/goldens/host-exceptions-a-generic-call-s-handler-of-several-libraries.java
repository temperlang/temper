package host_exceptions_a_generic_call_s_handler_of_several_libraries;

import count_errors.CountErrorsGlobal;
import count_errors.CountException;
import java.util.List;
import java.util.concurrent.CompletableFuture;
import java.util.function.IntSupplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class HostExceptionsAGenericCallSHandlerOfSeveralLibrariesGlobal {
    private HostExceptionsAGenericCallSHandlerOfSeveralLibrariesGlobal() {}

    static final Console console;

    public static int hostFails(int n) throws Oops {
        return HostExceptionsAGenericCallSHandlerOfSeveralLibrariesConnected.hostFails(n);
    }

    public static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    public static CompletableFuture<Integer> hostBroken() {
        return HostExceptionsAGenericCallSHandlerOfSeveralLibrariesConnected.hostBroken();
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
            counts = Core.listMapObjToInt(texts, t -> checked(CountErrorsGlobal.parseCount(t)));
        } catch (OopsException | CountException e) {
            console.log("caught " + e.getMessage());
            counts = List.<Integer>of();
        }
        return "[" + Core.listJoinInt(counts, ",", n -> Integer.toString(n)) + "]";
    }

    static {
        console = Core.getConsole(Logger.getLogger("host_exceptions_a_generic_call_s_handler_of_several_libraries"));
        console.log("before");
        console.log("counted " + counted(List.<String>of("zero", "zero")));
        console.log("counted " + counted(List.<String>of("zero", "nine")));
        console.log("counted " + counted(List.<String>of("two")));
        List<Integer> h;
        try {
            h = Core.listMapObjToInt(List.<String>of("zero"), t -> CountErrorsGlobal.parseCount(t) + hostFails(1));
        } catch (OopsException | CountException ignored) {
            h = List.<Integer>of(-1);
        }
        console.log("after " + Core.listGet(h, 0));
    }
}
