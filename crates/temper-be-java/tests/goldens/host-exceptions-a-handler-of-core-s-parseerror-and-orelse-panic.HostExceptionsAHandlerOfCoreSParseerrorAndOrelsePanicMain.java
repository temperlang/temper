package host_exceptions_a_handler_of_core_s_parseerror_and_orelse_panic;

import temper.core.Core;

public final class HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicMain {
    private HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("host_exceptions_a_handler_of_core_s_parseerror_and_orelse_panic.HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
