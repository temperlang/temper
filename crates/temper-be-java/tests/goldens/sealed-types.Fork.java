package sealed_types;

import temper.core.Nullable;

public final class Fork<T extends @Nullable Object> implements Tree<T> {
    public final Tree<T> left;
    public final Tree<T> right;

    public Fork(Tree<T> left, Tree<T> right) {
        this.left = left;
        this.right = right;
    }

    public Tree<T> getLeft() {
        return this.left;
    }

    public Tree<T> getRight() {
        return this.right;
    }

    public static final class Builder<T extends @Nullable Object> {
        @Nullable Tree<T> left;

        public Builder<T> left(Tree<T> left) {
            this.left = left;
            return this;
        }

        @Nullable Tree<T> right;

        public Builder<T> right(Tree<T> right) {
            this.right = right;
            return this;
        }

        public Fork<T> build() {
            if (left == null || right == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (left == null) {
                    _message.append(" left");
                }
                if (right == null) {
                    _message.append(" right");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Fork<T>(left, right);
        }
    }
}
