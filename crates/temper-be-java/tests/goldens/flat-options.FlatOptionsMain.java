package flat_options;

import temper.core.Core;

public final class FlatOptionsMain {
    private FlatOptionsMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("flat_options.FlatOptionsGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.waitUntilTasksComplete();
    }
}
