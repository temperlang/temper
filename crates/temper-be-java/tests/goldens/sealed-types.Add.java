package sealed_types;

import temper.core.Nullable;

public final class Add implements Expr {
    public final Expr left;
    public final Expr right;

    public Add(Expr left, Expr right) {
        this.left = left;
        this.right = right;
    }

    public Expr getLeft() {
        return this.left;
    }

    public Expr getRight() {
        return this.right;
    }

    public static final class Builder {
        @Nullable Expr left;

        public Builder left(Expr left) {
            this.left = left;
            return this;
        }

        @Nullable Expr right;

        public Builder right(Expr right) {
            this.right = right;
            return this;
        }

        public Add build() {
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
            return new Add(left, right);
        }
    }
}
