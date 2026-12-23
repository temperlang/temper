package reach;

import temper.core.Nullable;

final class TestPair {
    public final int n;
    public final int twice;

    public TestPair(int n, @Nullable Integer twice) {
        int twice2 = twice != null ? twice : n * 2;
        this.n = n;
        this.twice = twice2;
    }

    public TestPair(int n) {
        this(n, null);
    }

    public int getN() {
        return this.n;
    }

    public int getTwice() {
        return this.twice;
    }

    public static final class Builder {
        int n;
        boolean n__set;

        public Builder n(int n) {
            n__set = true;
            this.n = n;
            return this;
        }

        @Nullable Integer twice;

        public Builder twice(@Nullable Integer twice) {
            this.twice = twice;
            return this;
        }

        public TestPair build() {
            if (!n__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!n__set) {
                    _message.append(" n");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new TestPair(n, twice);
        }
    }
}
