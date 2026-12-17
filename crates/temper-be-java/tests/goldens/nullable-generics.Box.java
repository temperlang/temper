package nullable_generics;

import java.util.List;
import temper.core.Core;
import temper.core.Nullable;

public final class Box<T> {
    public final T item;

    public Box(T item) {
        this.item = item;
    }

    public List<@Nullable T> all() {
        return Core.<@Nullable T>listOf(this.item, null);
    }

    public T getItem() {
        return this.item;
    }
}
