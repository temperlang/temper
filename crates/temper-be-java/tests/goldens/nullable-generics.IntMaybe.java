package nullable_generics;

import temper.core.Nullable;

@FunctionalInterface
public interface IntMaybe {
    @Nullable Integer apply(int i);
}
