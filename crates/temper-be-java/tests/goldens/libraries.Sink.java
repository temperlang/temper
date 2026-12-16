package libraries;

import temper.core.Nullable;

public interface Sink<T extends @Nullable Object> {
    int take(T e);
}
