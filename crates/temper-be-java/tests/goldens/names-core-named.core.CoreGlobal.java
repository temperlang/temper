package core_named.core;

import temper.core.Core;

public final class CoreGlobal {
    private CoreGlobal() {}

    public static String greet(String who) {
        return "hello from " + who;
    }

    public static int share(int n, int d) {
        if (d == 0) {
            return 0;
        } else {
            return Core.div(n, d);
        }
    }
}
