package nullable_generics;

import temper.core.Nullable;

@FunctionalInterface
interface OnOr<T extends @Nullable Object> {
    @Nullable Integer apply(T f);
}
