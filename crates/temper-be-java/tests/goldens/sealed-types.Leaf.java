package sealed_types;

import temper.core.Nullable;

public final class Leaf<T extends @Nullable Object> implements Tree<T> {
    public final T value;

    public Leaf(T value) {
        this.value = value;
    }

    public T getValue() {
        return this.value;
    }
}
