package nullable_generics;

import temper.core.Nullable;

final class Cell<U> {
    public final U item;
    public final @Nullable U spare;

    public Cell(U item, @Nullable U spare) {
        this.item = item;
        this.spare = spare;
    }

    public U getItem() {
        return this.item;
    }

    public @Nullable U getSpare() {
        return this.spare;
    }

    public static final class Builder<U> {
        @Nullable U item;

        public Builder<U> item(U item) {
            this.item = item;
            return this;
        }

        @Nullable U spare;
        boolean spare__set;

        public Builder<U> spare(@Nullable U spare) {
            spare__set = true;
            this.spare = spare;
            return this;
        }

        public Cell<U> build() {
            if (item == null || !spare__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (item == null) {
                    _message.append(" item");
                }
                if (!spare__set) {
                    _message.append(" spare");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Cell<U>(item, spare);
        }
    }
}
