package host_declared_errors_host_error_passes_several_libraries_handler;

import count_errors.CountErrorsGlobal;
import count_errors.CountException;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class HostDeclaredErrorsHostErrorPassesSeveralLibrariesHandlerGlobal {
    private HostDeclaredErrorsHostErrorPassesSeveralLibrariesHandlerGlobal() {}

    public static int hostLookup(String key) throws NotFound {
        return HostDeclaredErrorsHostErrorPassesSeveralLibrariesHandlerConnected.hostLookup(key);
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("host_declared_errors_host_error_passes_several_libraries_handler"));
        console.log("before");
        int h;
        try {
            h = CountErrorsGlobal.parseCount("two") + hostLookup("bug");
        } catch (CountException | HostDeclaredErrorsException e) {
            console.log("caught " + e.getMessage());
            h = -1;
        }
        console.log("after " + h);
    }
}
