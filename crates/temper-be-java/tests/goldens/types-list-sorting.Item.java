package sorting;

final class Item {
    public final int key;
    public final int index;

    public Item(int key, int index) {
        this.key = key;
        this.index = index;
    }

    public int getKey() {
        return this.key;
    }

    public int getIndex() {
        return this.index;
    }

    public static final class Builder {
        int key;
        boolean key__set;

        public Builder key(int key) {
            key__set = true;
            this.key = key;
            return this;
        }

        int index;
        boolean index__set;

        public Builder index(int index) {
            index__set = true;
            this.index = index;
            return this;
        }

        public Item build() {
            if (!key__set || !index__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!key__set) {
                    _message.append(" key");
                }
                if (!index__set) {
                    _message.append(" index");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Item(key, index);
        }
    }
}
