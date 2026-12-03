package generics;

import temper.core.Nullable;

public interface Holder<T extends @Nullable Object> {
    T getHeld();
}
