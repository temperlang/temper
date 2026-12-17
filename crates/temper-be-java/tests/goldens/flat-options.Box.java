package flat_options;

import temper.core.Nullable;

public final class Box<T extends @Nullable Object> {
    public final T item;

    public Box(T item) {
        this.item = item;
    }

    public T get() {
        return this.item;
    }

    public T getItem() {
        return this.item;
    }
}
