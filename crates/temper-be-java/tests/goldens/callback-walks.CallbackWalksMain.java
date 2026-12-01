package callback_walks;

import temper.core.Core;

public final class CallbackWalksMain {
    private CallbackWalksMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("callback_walks.CallbackWalksGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
