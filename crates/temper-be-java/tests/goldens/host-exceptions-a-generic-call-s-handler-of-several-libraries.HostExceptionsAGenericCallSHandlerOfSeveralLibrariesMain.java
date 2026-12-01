package host_exceptions_a_generic_call_s_handler_of_several_libraries;

import temper.core.Core;

public final class HostExceptionsAGenericCallSHandlerOfSeveralLibrariesMain {
    private HostExceptionsAGenericCallSHandlerOfSeveralLibrariesMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("count_errors.CountErrorsGlobal");
            Class.forName("host_exceptions_a_generic_call_s_handler_of_several_libraries.HostExceptionsAGenericCallSHandlerOfSeveralLibrariesGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
