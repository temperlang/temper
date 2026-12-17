package error_causes;

import temper.core.Core;

public final class ErrorCausesMain {
    private ErrorCausesMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("error_causes.ErrorCausesGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
