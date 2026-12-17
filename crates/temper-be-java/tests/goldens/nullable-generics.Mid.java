package nullable_generics;

import temper.core.Nullable;

interface Mid<V extends @Nullable Object> extends Holder<V> {
    default String name() {
        return Holder.super.name();
    }
}
