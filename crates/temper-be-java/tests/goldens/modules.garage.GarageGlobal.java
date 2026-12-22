package modules.garage;

import modules.core.Ratio;
import modules.state.State;
import modules.state.StateGlobal;

public final class GarageGlobal {
    private GarageGlobal() {}

    static String kind(Engine engine) {
        if (engine instanceof Diesel) {
            return "diesel " + ((Diesel) engine).n;
        } else {
            return "other";
        }
    }

    public static String garage() {
        Ratio parts = new Ratio(1, 2);
        State state = new State(3);
        return kind(new Diesel(StateGlobal.firstId + 1)) + " parts " + parts.d + " state " + state.id;
    }
}
