package host_exceptions_a_failed_cast_passes_every_handler;

import temper.core.Core;

public final class HostExceptionsAFailedCastPassesEveryHandlerMain {
    private HostExceptionsAFailedCastPassesEveryHandlerMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("count_errors.CountErrorsGlobal");
            Class.forName("host_exceptions_a_failed_cast_passes_every_handler.HostExceptionsAFailedCastPassesEveryHandlerGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
