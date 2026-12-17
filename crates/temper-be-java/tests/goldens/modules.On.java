package modules;

import temper.core.Nullable;

public interface On<T extends @Nullable Object> {
    String apply(T f);
}
