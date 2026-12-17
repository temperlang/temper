package error_params;

import java.util.function.ToIntFunction;
import temper.core.Nullable;

final class Holder {
    public final int n;

    public Holder(ToIntFunction<String> f, String key) {
        this.n = f.applyAsInt(key);
    }

    public int getN() {
        return this.n;
    }

    public static final class Builder {
        @Nullable ToIntFunction<String> f;

        public Builder f(ToIntFunction<String> f) {
            this.f = f;
            return this;
        }

        @Nullable String key;

        public Builder key(String key) {
            this.key = key;
            return this;
        }

        public Holder build() {
            if (f == null || key == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (f == null) {
                    _message.append(" f");
                }
                if (key == null) {
                    _message.append(" key");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Holder(f, key);
        }
    }
}
