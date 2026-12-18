package nullable_generics;

import temper.core.Nullable;

@FunctionalInterface
public interface Mixed<T> {
    @Nullable Integer apply(@Nullable T x);
}
