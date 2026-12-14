package generic_references;

import temper.core.Nullable;

final class Holder {
    public final IntOp op;
    public final Same<String> same;

    public Holder(IntOp op, Same<String> same) {
        this.op = op;
        this.same = same;
    }

    public IntOp getOp() {
        return this.op;
    }

    public Same<String> getSame() {
        return this.same;
    }

    public static final class Builder {
        @Nullable IntOp op;

        public Builder op(IntOp op) {
            this.op = op;
            return this;
        }

        @Nullable Same<String> same;

        public Builder same(Same<String> same) {
            this.same = same;
            return this;
        }

        public Holder build() {
            if (op == null || same == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (op == null) {
                    _message.append(" op");
                }
                if (same == null) {
                    _message.append(" same");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Holder(op, same);
        }
    }
}
