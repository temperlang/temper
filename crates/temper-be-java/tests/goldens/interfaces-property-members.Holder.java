package property_members;

import java.util.List;
import temper.core.Core;
import temper.core.Nullable;

interface Holder<T extends @Nullable Object> {
    T getHeld();

    default List<T> heldAnd(T other) {
        return Core.<T>listOf(this.getHeld(), other);
    }
}
