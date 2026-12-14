package functions;

import temper.core.Nullable;

@FunctionalInterface
interface Flip<A extends @Nullable Object, B extends @Nullable Object> {
    A apply(B b);
}
