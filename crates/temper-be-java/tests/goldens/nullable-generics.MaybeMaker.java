package nullable_generics;

import temper.core.Nullable;

@FunctionalInterface
public interface MaybeMaker {
    @Nullable IntMaybe apply(int i);
}
