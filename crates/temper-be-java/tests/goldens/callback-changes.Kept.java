package callback_changes;

import temper.core.Nullable;

final class Kept {
    public final String s;

    public Kept(String s, Hook cb) {
        cb.apply();
        this.s = s;
    }

    public String getS() {
        return this.s;
    }

    public static final class Builder {
        @Nullable String s;

        public Builder s(String s) {
            this.s = s;
            return this;
        }

        @Nullable Hook cb;

        public Builder cb(Hook cb) {
            this.cb = cb;
            return this;
        }

        public Kept build() {
            if (s == null || cb == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (s == null) {
                    _message.append(" s");
                }
                if (cb == null) {
                    _message.append(" cb");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Kept(s, cb);
        }
    }
}
