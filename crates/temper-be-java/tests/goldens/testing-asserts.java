package asserts;

public final class AssertsGlobal {
    private AssertsGlobal() {}

    static double normSquared(Vec2 vec) {
        return vec.x * vec.x + vec.y * vec.y;
    }

    static void initStatics() {}
}
