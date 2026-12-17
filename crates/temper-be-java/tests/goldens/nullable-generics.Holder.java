package nullable_generics;

import temper.core.Nullable;

interface Holder<T extends @Nullable Object> {
    T get();

    default String name() {
        return "h";
    }
}
