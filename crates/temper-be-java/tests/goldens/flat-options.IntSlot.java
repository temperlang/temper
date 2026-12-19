package flat_options;

import temper.core.Nullable;

final class IntSlot implements Slot<@Nullable Integer> {
    private @Nullable Integer v;

    public IntSlot(@Nullable Integer v) {
        this.v = v;
    }

    public @Nullable Integer getValue() {
        return this.v;
    }

    public void setValue(@Nullable Integer x) {
        this.v = x;
    }
}
