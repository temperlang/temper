package myers_diff;

import temper.core.Nullable;

@FunctionalInterface
public interface Equivalence<T extends @Nullable Object> {
    boolean apply(T a, T b);
}
