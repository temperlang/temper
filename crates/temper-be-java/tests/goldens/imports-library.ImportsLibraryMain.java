package imports_library;

import temper.core.Core;

public final class ImportsLibraryMain {
    private ImportsLibraryMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("modules.core.CoreGlobal");
            Class.forName("modules.helpers.HelpersGlobal");
            Class.forName("renamed.RenamedGlobal");
            Class.forName("modules.state.StateGlobal");
            Class.forName("modules.ModulesGlobal");
            Class.forName("imports_library.ImportsLibraryGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.waitUntilTasksComplete();
    }
}
