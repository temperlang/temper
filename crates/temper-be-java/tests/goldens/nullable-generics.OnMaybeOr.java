package nullable_generics;

import temper.core.Nullable;

@FunctionalInterface
public interface OnMaybeOr {
    @Nullable Integer apply(@Nullable IntMaybe f);
}
