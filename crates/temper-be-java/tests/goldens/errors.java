package errors;

import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class ErrorsGlobal {
    private ErrorsGlobal() {}

    public static int good(int x) {
        return x + 1;
    }

    static int mismatched(int x) {
        throw new AssertionError("panic");
    }

    static int undeclared() {
        throw new AssertionError("panic");
    }

    static int unknownType(Object x) {
        return 1;
    }

    static int afterUnclosed(int x) {
        return x * 3;
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("errors"));
        Box box = new Box(3);
        console.log(good(1) + " " + unknownType(1) + " " + afterUnclosed(2) + " " + box.get());
        console.log(Integer.toString(mismatched(1)));
        console.log(Integer.toString(undeclared()));
    }
}
