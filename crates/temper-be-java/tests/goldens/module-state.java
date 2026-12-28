package module_state;

import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class ModuleStateGlobal {
    private ModuleStateGlobal() {}

    public static final String greeting;
    static volatile int count;
    static final int limit;
    public static volatile int total;
    public static volatile int ticks;
    static final List<String> prefixes;
    public static final Palette favorite;
    static volatile int steps;

    static int bump() {
        synchronized (ModuleStateGlobal.class) {
            count = count + 1;
        }
        total = total + count;
        return count;
    }

    public static void writeTicks(int n) {
        ticks = n;
    }

    public static void tick() {
        synchronized (ModuleStateGlobal.class) {
            ticks = ticks + 1;
        }
    }

    static int stepTwice() {
        synchronized (ModuleStateGlobal.class) {
            steps = steps + 1;
        }
        int stepped = step();
        return stepped + steps;
    }

    static int step() {
        synchronized (ModuleStateGlobal.class) {
            steps = steps + 1;
        }
        return steps;
    }

    public static String report() {
        return greeting + " " + bump() + " of " + limit + " " + total;
    }

    static void initStatics() {}

    static {
        Console console = Core.getConsole(Logger.getLogger("module_state"));
        greeting = "hi";
        count = 0;
        limit = 3;
        total = 10;
        ticks = 0;
        int local = 1;
        prefixes = List.<String>of("p-");
        Palette.warm = Palette.named("warm");
        favorite = Palette.warm;
        steps = 0;
        local = local + limit;
        console.log(report());
        console.log(report());
        console.log("local " + local);
        console.log(Palette.warm.name + " " + favorite.name);
        console.log("then " + stepTwice());
    }
}
