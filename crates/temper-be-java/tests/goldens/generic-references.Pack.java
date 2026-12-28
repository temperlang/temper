package generic_references;

import java.util.List;
import java.util.function.Function;
import temper.core.Nullable;

final class Pack<T extends @Nullable Object> {
    public final List<Function<T, T>> fs;
    public @Nullable Function<T, T> last;

    public Pack(List<Function<T, T>> fs, @Nullable Function<T, T> last) {
        this.fs = fs;
        this.last = last;
    }

    public List<Function<T, T>> getFs() {
        return this.fs;
    }

    public @Nullable Function<T, T> getLast() {
        return this.last;
    }

    public void setLast(@Nullable Function<T, T> newLast) {
        this.last = newLast;
    }

    public static final class Builder<T extends @Nullable Object> {
        @Nullable List<Function<T, T>> fs;

        public Builder<T> fs(List<Function<T, T>> fs) {
            this.fs = fs;
            return this;
        }

        @Nullable Function<T, T> last;
        boolean last__set;

        public Builder<T> last(@Nullable Function<T, T> last) {
            last__set = true;
            this.last = last;
            return this;
        }

        public Pack<T> build() {
            if (fs == null || !last__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (fs == null) {
                    _message.append(" fs");
                }
                if (!last__set) {
                    _message.append(" last");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Pack<T>(fs, last);
        }
    }
}
