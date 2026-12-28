package spreads;

import temper.core.Nullable;

final class Counted {
    public final int n;
    public final String tag;
    public static final int zero = 0;
    public static final String label = "c";

    public Counted(int n, String tag) {
        this.n = n;
        this.tag = tag;
    }

    public static Counted one() {
        return new Counted(1, Counted.label);
    }

    public int getN() {
        return this.n;
    }

    public String getTag() {
        return this.tag;
    }

    public static final class Builder {
        public static Builder from(Counted old) {
            return new Builder().n(old.n).tag(old.tag);
        }

        int n;
        boolean n__set;

        public Builder n(int n) {
            n__set = true;
            this.n = n;
            return this;
        }

        @Nullable String tag;

        public Builder tag(String tag) {
            this.tag = tag;
            return this;
        }

        public Counted build() {
            if (!n__set || tag == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!n__set) {
                    _message.append(" n");
                }
                if (tag == null) {
                    _message.append(" tag");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Counted(n, tag);
        }
    }
}
