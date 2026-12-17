package flat_options;

import temper.core.Nullable;

final class Cell<V> {
    public @Nullable V held;

    public Cell(@Nullable V held) {
        this.held = held;
    }

    public @Nullable V swap(@Nullable V v) {
        @Nullable V old = this.held;
        this.held = v;
        return old;
    }

    public @Nullable V getHeld() {
        return this.held;
    }

    public void setHeld(@Nullable V newHeld) {
        this.held = newHeld;
    }
}
