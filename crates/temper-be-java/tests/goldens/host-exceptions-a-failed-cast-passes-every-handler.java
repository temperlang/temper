package host_exceptions_a_failed_cast_passes_every_handler;

import count_errors.CountErrorsGlobal;
import count_errors.CountException;
import java.util.List;
import java.util.concurrent.CompletableFuture;
import java.util.function.IntSupplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class HostExceptionsAFailedCastPassesEveryHandlerGlobal {
    private HostExceptionsAFailedCastPassesEveryHandlerGlobal() {}

    public static int hostFails(int n) throws Oops {
        return HostExceptionsAFailedCastPassesEveryHandlerConnected.hostFails(n);
    }

    public static int specific(IntSupplier f) {
        try {
            return f.getAsInt();
        } catch (Oops ignored) {
            return -1;
        }
    }

    public static CompletableFuture<Integer> hostBroken() {
        return HostExceptionsAFailedCastPassesEveryHandlerConnected.hostBroken();
    }

    static int checked(int n) throws Oops {
        if (n < 0) {
            throw new Oops();
        }
        return n;
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("host_exceptions_a_failed_cast_passes_every_handler"));
        console.log("before");
        List<Shape> shapes = List.<Shape>of(new Square(2), new Circle());
        int total;
        try {
            int side = Core.cast(Square.class, Core.listGet(shapes, 1)).side;
            total = CountErrorsGlobal.parseCount("two") + checked(side);
        } catch (CountException | OopsException e) {
            console.log("caught " + e.getMessage());
            total = -1;
        }
        console.log("after " + total);
    }
}
