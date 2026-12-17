package error_jumps;

import temper.core.Core;

public final class ErrorJumpsMain {
    private ErrorJumpsMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("error_jumps.ErrorJumpsGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
