package trailing_quest;

import temper.core.Core;
import temper.core.Nullable;

final class Box {
    public final String label;
    public final @Nullable Box inner;

    public Box(String label, @Nullable Box inner) {
        this.label = label;
        this.inner = inner;
    }

    public @Nullable Integer getDepth() {
        Box t;
        @Nullable Box subject = this.inner;
        if (subject == null) {
            return null;
        } else {
            t = subject;
        }
        return t.labelLength() + 1;
    }

    public int labelLength() {
        return Core.stringCountBetween(this.label, 0, this.label.length());
    }

    public String getLabel() {
        return this.label;
    }

    public @Nullable Box getInner() {
        return this.inner;
    }

    public static final class Builder {
        String label;

        public Builder label(String label) {
            this.label = label;
            return this;
        }

        @Nullable Box inner;
        boolean inner__set;

        public Builder inner(@Nullable Box inner) {
            inner__set = true;
            this.inner = inner;
            return this;
        }

        public Box build() {
            if (label == null || !inner__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (label == null) {
                    _message.append(" label");
                }
                if (!inner__set) {
                    _message.append(" inner");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Box(label, inner);
        }
    }
}
