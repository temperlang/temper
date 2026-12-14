package functions;

import temper.core.Nullable;

@FunctionalInterface
interface Tagged<T extends @Nullable Object> {
    int apply(int x);
}
