package host_exceptions_a_remainder_by_zero_passes_every_handler;

import temper.core.Core;

public final class HostExceptionsARemainderByZeroPassesEveryHandlerMain {
    private HostExceptionsARemainderByZeroPassesEveryHandlerMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("host_exceptions_a_remainder_by_zero_passes_every_handler.HostExceptionsARemainderByZeroPassesEveryHandlerGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
