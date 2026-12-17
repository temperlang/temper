package nullable_generics;

import temper.core.Nullable;

interface Valued<T extends @Nullable Object> {
    T getValue();
}
