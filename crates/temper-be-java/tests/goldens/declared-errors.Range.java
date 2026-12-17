package declared_errors;

import temper.core.Core;
import temper.core.Nullable;

@SuppressWarnings("serial")
final class Range extends DeclaredErrorsException {
    public final int low;
    public final double high;
    private final String secret;
    public final @Nullable String note;

    public Range(int low, double high, String secret) {
        this.low = low;
        this.high = high;
        this.secret = secret;
        this.note = null;
    }

    public boolean isHasSecret() {
        return !this.secret.isEmpty();
    }

    public String getMessage() {
        return "range (low: " + this.low + ", high: " + Core.float64ToString(this.high) + ", note: " + (this.note == null ? "null" : this.note) + ")";
    }

    public int getLow() {
        return this.low;
    }

    public double getHigh() {
        return this.high;
    }

    public @Nullable String getNote() {
        return this.note;
    }

    public static final class Builder {
        int low;
        boolean low__set;

        public Builder low(int low) {
            low__set = true;
            this.low = low;
            return this;
        }

        double high;
        boolean high__set;

        public Builder high(double high) {
            high__set = true;
            this.high = high;
            return this;
        }

        @Nullable String secret;

        public Builder secret(String secret) {
            this.secret = secret;
            return this;
        }

        public Range build() {
            if (!low__set || !high__set || secret == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!low__set) {
                    _message.append(" low");
                }
                if (!high__set) {
                    _message.append(" high");
                }
                if (secret == null) {
                    _message.append(" secret");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Range(low, high, secret);
        }
    }
}
