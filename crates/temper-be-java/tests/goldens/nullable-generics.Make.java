package nullable_generics;

import temper.core.Nullable;

@FunctionalInterface
interface Make<T extends @Nullable Object> {
    T apply(int i);
}
