package panic_causes_uncaught_error_rethrown;

import temper.core.Core;

public final class PanicCausesUncaughtErrorRethrownMain {
    private PanicCausesUncaughtErrorRethrownMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("panic_causes_uncaught_error_rethrown.PanicCausesUncaughtErrorRethrownGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
