package modules.state;

public final class Both<T> {
    public final T first;
    public final T second;

    public Both(T first, T second) {
        this.first = first;
        this.second = second;
    }

    public T getFirst() {
        return this.first;
    }

    public T getSecond() {
        return this.second;
    }

    public static final class Builder<T> {
        public static <T> Builder<T> from(Both<T> old) {
            return new Builder<T>().first(old.first).second(old.second);
        }

        T first;
        boolean first__set;

        public Builder<T> first(T first) {
            first__set = true;
            this.first = first;
            return this;
        }

        T second;
        boolean second__set;

        public Builder<T> second(T second) {
            second__set = true;
            this.second = second;
            return this;
        }

        public Both<T> build() {
            if (!first__set || !second__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!first__set) {
                    _message.append(" first");
                }
                if (!second__set) {
                    _message.append(" second");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Both<>(first, second);
        }
    }
}
