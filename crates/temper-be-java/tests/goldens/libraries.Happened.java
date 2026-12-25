package libraries;

import temper.core.Nullable;

public final class Happened<T extends @Nullable Object> implements Effect<T> {
    public final T event;

    public Happened(T event) {
        this.event = event;
    }

    public T getEvent() {
        return this.event;
    }
}
