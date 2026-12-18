package locals;

import temper.core.Nullable;

@FunctionalInterface
interface Handler<T extends @Nullable Object> {
    void apply(T item);
}
