package generic_references;

import temper.core.Core;

public final class GenericReferencesMain {
    private GenericReferencesMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("generic_references.GenericReferencesGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.waitUntilTasksComplete();
    }
}
