package nullable_generics;

import temper.core.Nullable;

@FunctionalInterface
public interface OnMaybe {
    @Nullable Integer apply(IntMaybe f);
}
