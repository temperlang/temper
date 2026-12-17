package host_declared_errors_several_libraries;

import count_errors.CountErrorsGlobal;
import count_errors.CountException;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class HostDeclaredErrorsSeveralLibrariesGlobal {
    private HostDeclaredErrorsSeveralLibrariesGlobal() {}

    static final Console console;

    public static int hostLookup(String key) throws NotFound {
        return HostDeclaredErrorsSeveralLibrariesConnected.hostLookup(key);
    }

    static int total(String key, String count) {
        try {
            return hostLookup(key) + CountErrorsGlobal.parseCount(count);
        } catch (HostDeclaredErrorsException | CountException e) {
            console.log("caught " + Core.errorMessage(e));
            return e instanceof NotFound ? -1 : -2;
        }
    }

    static int reading(String key, String count) throws Unreadable {
        try {
            return hostLookup(key) + CountErrorsGlobal.parseCount(count);
        } catch (HostDeclaredErrorsException | CountException failure) {
            throw Core.withCause(new Unreadable(key), failure);
        }
    }

    static int nonzero(int n) throws Zero {
        if (n == 0) {
            throw new Zero();
        } else {
            return n;
        }
    }

    static int ratio(String key, String count) {
        try {
            return Core.div(hostLookup(key), nonzero(CountErrorsGlobal.parseCount(count)));
        } catch (HostDeclaredErrorsException | Problem | CountException ignored) {
            return -9;
        }
    }

    static {
        console = Core.getConsole(Logger.getLogger("host_declared_errors_several_libraries"));
        console.log("before");
        console.log(total("a", "two") + " " + total("z", "two") + " " + total("a", "x"));
        int r;
        try {
            r = reading("a", "x");
        } catch (Unreadable e) {
            String t = Core.errorMessage(e) + ", caused by ";
            @Nullable RuntimeException subject2 = Core.errorCause(e);
            @Nullable String subject = subject2 == null ? null : Core.errorMessage(subject2);
            console.log(t + (subject == null ? "nothing" : subject));
            r = 0;
        }
        console.log(r + " " + ratio("a", "two") + " " + ratio("a", "zero") + " " + ratio("a", "x") + " " + ratio("z", "two"));
        CountErrorsGlobal.parseCount("x");
        console.log("after");
    }
}
