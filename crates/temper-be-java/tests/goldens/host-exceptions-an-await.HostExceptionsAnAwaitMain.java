package host_exceptions_an_await;

import temper.core.Core;

public final class HostExceptionsAnAwaitMain {
    private HostExceptionsAnAwaitMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("host_exceptions_an_await.HostExceptionsAnAwaitGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
