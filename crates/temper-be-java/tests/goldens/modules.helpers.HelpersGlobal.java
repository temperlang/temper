package modules.helpers;

import java.util.logging.Logger;
import modules.helpers.deep.DeepGlobal;
import temper.core.Core;
import temper.core.Core.Console;

public final class HelpersGlobal {
    private HelpersGlobal() {}

    public static final int base;
    public static volatile int calls;

    public static int twice(int x) {
        return x * 2;
    }

    public static int intDoubled(int x) {
        return twice(x);
    }

    public static int applied(Rule rule, int x) {
        return rule.apply(x);
    }

    public static Rule ruleOf(int k) {
        return x -> x + k;
    }

    public static int bump() {
        synchronized (HelpersGlobal.class) {
            calls = calls + 1;
        }
        return calls;
    }

    public static String combined(Combine combine, int k) {
        Fns.ObjIntObjFunction<String, String, String> pad = (a, n, b) -> combine.apply(a, n * 10, b);
        return pad.apply("<", k, ">");
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("modules.helpers"));
        base = 10;
        calls = 0;
        console.log(DeepGlobal.greet("helpers"));
    }
}
