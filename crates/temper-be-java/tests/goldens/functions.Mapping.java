package functions;

import temper.core.Nullable;

@FunctionalInterface
interface Mapping<A extends @Nullable Object, B extends @Nullable Object> {
    B apply(A a);
}
