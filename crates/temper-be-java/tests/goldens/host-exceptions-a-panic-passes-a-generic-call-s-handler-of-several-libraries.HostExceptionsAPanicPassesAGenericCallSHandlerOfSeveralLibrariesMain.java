package host_exceptions_a_panic_passes_a_generic_call_s_handler_of_several_libraries;

import temper.core.Core;

public final class HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesMain {
    private HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("count_errors.CountErrorsGlobal");
            Class.forName("host_exceptions_a_panic_passes_a_generic_call_s_handler_of_several_libraries.HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
