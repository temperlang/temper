package flat_options;

import temper.core.Nullable;

public final class Fixed implements Source<Named> {
    private final @Nullable Named held;

    public Fixed(@Nullable Named held) {
        this.held = held;
    }

    public @Nullable Named get() {
        return this.held;
    }
}
