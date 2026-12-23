package reach;

final class TestPair {
    public final int n;
    public final int twice;

    public TestPair(int n, int twice) {
        this.n = n;
        this.twice = twice;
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

        int twice;
        boolean twice__set;

        public Builder twice(int twice) {
            twice__set = true;
            this.twice = twice;
            return this;
        }

        public TestPair build() {
            if (!n__set || !twice__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!n__set) {
                    _message.append(" n");
                }
                if (!twice__set) {
                    _message.append(" twice");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new TestPair(n, twice);
        }
    }
}
