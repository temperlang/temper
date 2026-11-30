package host_exceptions_specific_handler;

import temper.core.Core;

public final class HostExceptionsSpecificHandlerMain {
    private HostExceptionsSpecificHandlerMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("host_exceptions_specific_handler.HostExceptionsSpecificHandlerGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
