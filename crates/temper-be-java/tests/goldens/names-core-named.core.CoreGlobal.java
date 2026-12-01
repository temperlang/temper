package core_named.core;

public final class CoreGlobal {
    private CoreGlobal() {}

    public static String greet(String who) {
        return "hello from " + who;
    }

    public static int share(int n, int d) {
        if (d == 0) {
            return 0;
        } else {
            return n / d;
        }
    }
}
