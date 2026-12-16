package classes;

import temper.core.Nullable;

interface Failing<T extends @Nullable Object> {
    T fail();
}
