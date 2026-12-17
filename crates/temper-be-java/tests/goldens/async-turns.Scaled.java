package async_turns;

import java.util.function.IntUnaryOperator;
import temper.core.Nullable;

public final class Scaled {
    public final int factor;
    public final IntUnaryOperator adjust;

    public Scaled(int factor, IntUnaryOperator adjust) {
        this.factor = factor;
        this.adjust = adjust;
    }

    public int applied(IntUnaryOperator f) {
        IntUnaryOperator a = this.adjust;
        return a.applyAsInt(f.applyAsInt(this.factor));
    }

    public int getFactor() {
        return this.factor;
    }

    public IntUnaryOperator getAdjust() {
        return this.adjust;
    }

    public static final class Builder {
        int factor;
        boolean factor__set;

        public Builder factor(int factor) {
            factor__set = true;
            this.factor = factor;
            return this;
        }

        @Nullable IntUnaryOperator adjust;

        public Builder adjust(IntUnaryOperator adjust) {
            this.adjust = adjust;
            return this;
        }

        public Scaled build() {
            if (!factor__set || adjust == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!factor__set) {
                    _message.append(" factor");
                }
                if (adjust == null) {
                    _message.append(" adjust");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Scaled(factor, adjust);
        }
    }
}
