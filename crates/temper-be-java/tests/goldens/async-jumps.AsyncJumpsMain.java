package async_jumps;

import temper.core.Core;

public final class AsyncJumpsMain {
    private AsyncJumpsMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("async_jumps.AsyncJumpsGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.waitUntilTasksComplete();
    }
}
