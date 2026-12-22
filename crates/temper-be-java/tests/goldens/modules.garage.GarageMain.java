package modules.garage;

import temper.core.Core;

public final class GarageMain {
    private GarageMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("modules.core.CoreGlobal");
            Class.forName("modules.state.StateGlobal");
            Class.forName("modules.garage.GarageGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.waitUntilTasksComplete();
    }
}
