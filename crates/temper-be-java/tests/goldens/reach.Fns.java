package reach;

import temper.core.Nullable;

final class Fns {
    interface IntObjIntToIntFunction<T2 extends @Nullable Object> {
        int applyAsInt(int arg1, T2 arg2, int arg3);
    }

    interface ObjIntObjPredicate<T1 extends @Nullable Object, T3 extends @Nullable Object> {
        boolean test(T1 arg1, int arg2, T3 arg3);
    }
}
