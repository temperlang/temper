package locals;

import temper.core.Nullable;

final class Trio<T extends @Nullable Object> {
    public final T a;
    public final T b;
    public final T c;

    public Trio(T a, T b, T c) {
        this.a = a;
        this.b = b;
        this.c = c;
    }

    public T last() {
        Fns.ObjObjObjFunction<T, T, T, T> pick = (x, y, z) -> z;
        return pick.apply(this.a, this.b, this.c);
    }

    public T getA() {
        return this.a;
    }

    public T getB() {
        return this.b;
    }

    public T getC() {
        return this.c;
    }

    public static final class Builder<T extends @Nullable Object> {
        @Nullable T a;
        boolean a__set;

        public Builder<T> a(T a) {
            a__set = true;
            this.a = a;
            return this;
        }

        @Nullable T b;
        boolean b__set;

        public Builder<T> b(T b) {
            b__set = true;
            this.b = b;
            return this;
        }

        @Nullable T c;
        boolean c__set;

        public Builder<T> c(T c) {
            c__set = true;
            this.c = c;
            return this;
        }

        @SuppressWarnings("NullAway")
        public Trio<T> build() {
            if (!a__set || !b__set || !c__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!a__set) {
                    _message.append(" a");
                }
                if (!b__set) {
                    _message.append(" b");
                }
                if (!c__set) {
                    _message.append(" c");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Trio<T>(a, b, c);
        }
    }
}
