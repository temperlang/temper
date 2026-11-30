package host_exceptions_several_libraries_handler;

import temper.core.Core;

public final class HostExceptionsSeveralLibrariesHandlerMain {
    private HostExceptionsSeveralLibrariesHandlerMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("count_errors.CountErrorsGlobal");
            Class.forName("host_exceptions_several_libraries_handler.HostExceptionsSeveralLibrariesHandlerGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
