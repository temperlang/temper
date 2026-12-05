package pure_virtual;

import temper.core.Nullable;

interface Wrapper<T extends @Nullable Object> {
    T wrap(T item);
}
