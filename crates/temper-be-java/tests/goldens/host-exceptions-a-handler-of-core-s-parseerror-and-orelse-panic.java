package host_exceptions_a_handler_of_core_s_parseerror_and_orelse_panic;

import java.util.concurrent.CompletableFuture;
import java.util.function.IntSupplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.ParseError;

public final class HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicGlobal {
    private HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicGlobal() {}

    public static int hostFails(int n) throws Oops {
        return HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicConnected.hostFails(n);
    }

    public static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    public static CompletableFuture<Integer> hostBroken() {
        return HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicConnected.hostBroken();
    }

    static int parsed(String text) throws ParseError {
        int n = Core.stringToInt(text);
        int t;
        try {
            t = hostFails(1);
        } catch (Oops failure) {
            throw new AssertionError("panic", failure);
        }
        return n + t;
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("host_exceptions_a_handler_of_core_s_parseerror_and_orelse_panic"));
        console.log("before");
        int v;
        try {
            v = parsed("1");
        } catch (ParseError ignored) {
            v = -1;
        }
        console.log("after " + v);
    }
}
