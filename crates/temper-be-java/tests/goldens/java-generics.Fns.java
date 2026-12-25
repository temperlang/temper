package java_generics;

import temper.core.Nullable;

final class Fns {
    interface ObjIntObjToIntFunction<T1 extends @Nullable Object, T3 extends @Nullable Object> {
        int applyAsInt(T1 arg1, int arg2, T3 arg3);
    }

    interface ObjObjObjFunction<T1 extends @Nullable Object, T2 extends @Nullable Object, T3 extends @Nullable Object, R extends @Nullable Object> {
        R apply(T1 arg1, T2 arg2, T3 arg3);
    }
}
