package nullable_generics;

import temper.core.Nullable;

final class IntSink implements Sink<@Nullable Integer> {
    public @Nullable Integer last;

    public IntSink() {
        this.last = 0;
    }

    public void put(@Nullable Integer x) {
        this.last = x;
    }

    public @Nullable Integer getLast() {
        return this.last;
    }

    public void setLast(@Nullable Integer newLast) {
        this.last = newLast;
    }
}
