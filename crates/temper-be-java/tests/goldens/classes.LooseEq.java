package classes;

import temper.core.Nullable;

@FunctionalInterface
interface LooseEq {
    boolean apply(@Nullable Loose a, @Nullable Loose b);
}
