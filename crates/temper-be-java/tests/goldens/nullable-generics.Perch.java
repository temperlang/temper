package nullable_generics;

import temper.core.Nullable;

final class Perch<U> {
    public @Nullable U held;

    public Perch(@Nullable U held) {
        this.held = held;
    }

    public @Nullable U getHeld() {
        return this.held;
    }

    public void setHeld(@Nullable U newHeld) {
        this.held = newHeld;
    }
}
