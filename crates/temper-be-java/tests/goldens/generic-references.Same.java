package generic_references;

import temper.core.Nullable;

@FunctionalInterface
interface Same<T extends @Nullable Object> {
    T apply(T x);
}
