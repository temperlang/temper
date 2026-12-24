package locals.function;

import temper.core.Nullable;

public interface ObjIntObjFunction<T1 extends @Nullable Object, T3 extends @Nullable Object, R extends @Nullable Object> {
    R apply(T1 arg1, int arg2, T3 arg3);
}
