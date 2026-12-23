package sorting;

import temper.core.Core;

final class Random {
    private long seed;

    public Random(long seed) {
        this.seed = seed;
    }

    public int next(int limit) {
        this.seed = (this.seed * 16807L) % 2147483647L;
        long value;
        try {
            value = Core.modIntInt(this.seed, (long) limit);
        } catch (RuntimeException ignored) {
            throw new AssertionError("panic");
        }
        return (int) value;
    }

    public long getState() {
        return this.seed;
    }
}
