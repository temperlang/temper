package namespaces.shapes;

import temper.core.Nullable;

public final class Box<T extends @Nullable Object> {
    public final T value;

    public Box(T value) {
        this.value = value;
    }

    public T getValue() {
        return this.value;
    }
}
