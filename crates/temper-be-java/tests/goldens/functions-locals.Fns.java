package locals;

import temper.core.Nullable;

final class Fns {
    interface IntObjConsumer<T2 extends @Nullable Object> {
        void accept(int arg1, T2 arg2);
    }

    interface ObjIntDoubleConsumer<T1 extends @Nullable Object> {
        void accept(T1 arg1, int arg2, double arg3);
    }

    interface ObjIntDoubleToDoubleFunction<T1 extends @Nullable Object> {
        double applyAsDouble(T1 arg1, int arg2, double arg3);
    }

    interface ObjIntObjFunction<T1 extends @Nullable Object, T3 extends @Nullable Object, R extends @Nullable Object> {
        R apply(T1 arg1, int arg2, T3 arg3);
    }

    interface ObjObjObjFunction<T1 extends @Nullable Object, T2 extends @Nullable Object, T3 extends @Nullable Object, R extends @Nullable Object> {
        R apply(T1 arg1, T2 arg2, T3 arg3);
    }

    interface ObjObjObjPredicate<T1 extends @Nullable Object, T2 extends @Nullable Object, T3 extends @Nullable Object> {
        boolean test(T1 arg1, T2 arg2, T3 arg3);
    }
}
