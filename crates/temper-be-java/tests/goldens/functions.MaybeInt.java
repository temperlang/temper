package functions;

import temper.core.Nullable;

@FunctionalInterface
interface MaybeInt {
    @Nullable Integer apply(int n);
}
