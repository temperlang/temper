package core_shadows;

import core_shadows.mine.MineGlobal;
import java.util.List;
import java.util.function.IntSupplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class CoreShadowsGlobal {
    private CoreShadowsGlobal() {}

    static int bump(int console) {
        return console + 1;
    }

    static int drops() {
        class NCell {
            int value;
        }
        final NCell n = new NCell();
        n.value = 0;
        IntSupplier counted = () -> {
            n.value = n.value + 1;
            return n.value;
        };
        counted.getAsInt();
        int ignored = counted.getAsInt() + 1;
        boolean ignored2 = counted.getAsInt() == 3;
        List.<Integer>of(counted.getAsInt(), 4);
        return n.value;
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("core_shadows"));
        console.log(Integer.toString(MineGlobal.summary()));
        String s = "core's string";
        console.log(s);
        List<Integer> xs = List.<Integer>of(1, 2);
        console.log(Integer.toString(xs.size()));
        console.log(Integer.toString(bump(5)));
        console.log(Integer.toString(drops()));
    }
}
