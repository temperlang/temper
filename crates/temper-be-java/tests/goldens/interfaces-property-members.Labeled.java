package property_members;

import java.util.List;
import temper.core.Nullable;

interface Labeled<L extends @Nullable Object, T extends @Nullable Object> extends Holder<T> {
    String label(L l);

    default List<T> heldAnd(T other) {
        return Holder.super.heldAnd(other);
    }
}
