package locals.function;

import temper.core.Nullable;

public interface IntObjConsumer<T2 extends @Nullable Object> {
    void accept(int arg1, T2 arg2);
}
