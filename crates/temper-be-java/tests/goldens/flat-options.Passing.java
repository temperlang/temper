package flat_options;

import temper.core.Nullable;

public final class Passing<W extends Named> implements Source<W> {
    private final @Nullable W held;

    public Passing(@Nullable W held) {
        this.held = held;
    }

    public @Nullable W get() {
        return this.held;
    }
}
