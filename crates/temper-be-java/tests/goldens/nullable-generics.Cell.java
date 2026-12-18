package nullable_generics;

import temper.core.Nullable;

public final class Cell<V> {
    public @Nullable V held;

    public Cell(@Nullable V held) {
        this.held = held;
    }

    public @Nullable V getHeld() {
        return this.held;
    }

    public void setHeld(@Nullable V newHeld) {
        this.held = newHeld;
    }
}
