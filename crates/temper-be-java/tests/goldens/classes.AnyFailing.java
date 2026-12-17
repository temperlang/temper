package classes;

import temper.core.Nullable;

final class AnyFailing<T extends @Nullable Object> implements Failing<T> {
    public AnyFailing() {}

    public T fail() {
        throw new AssertionError("panic");
    }
}
