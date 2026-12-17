package nullable_generics;

import temper.core.Nullable;

interface Sink<T extends @Nullable Object> {
    void put(T x);
}
