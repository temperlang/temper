package host_exceptions_division_by_zero_passes_every_handler;

import temper.core.Core;

public final class HostExceptionsDivisionByZeroPassesEveryHandlerMain {
    private HostExceptionsDivisionByZeroPassesEveryHandlerMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("host_exceptions_division_by_zero_passes_every_handler.HostExceptionsDivisionByZeroPassesEveryHandlerGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
