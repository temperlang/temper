package nullable_generics;

import java.util.List;
import temper.core.Core;
import temper.core.Nullable;

public final class Labeled<T> implements Pile<T> {
    public final T top;
    public final T label;

    public Labeled(T top, T label) {
        this.top = top;
        this.label = label;
    }

    public List<@Nullable T> all() {
        return Core.<@Nullable T>listOf(this.top, null);
    }

    public T getTop() {
        return this.top;
    }

    public T getLabel() {
        return this.label;
    }

    public static final class Builder<T> {
        @Nullable T top;

        public Builder<T> top(T top) {
            this.top = top;
            return this;
        }

        @Nullable T label;

        public Builder<T> label(T label) {
            this.label = label;
            return this;
        }

        public Labeled<T> build() {
            if (top == null || label == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (top == null) {
                    _message.append(" top");
                }
                if (label == null) {
                    _message.append(" label");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Labeled<T>(top, label);
        }
    }
}
