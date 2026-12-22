package nullable_generics;

import temper.core.Nullable;

@FunctionalInterface
public interface Making<R extends @Nullable Object> {
    R apply();
}
