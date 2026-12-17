package error_causes;

import temper.core.Nullable;

@SuppressWarnings("serial")
public final class Wrapped extends ErrorCausesException {
    public final String label;
    public final @Nullable Wrapped first;

    public Wrapped(String label, @Nullable Wrapped first) {
        this.label = label;
        this.first = first;
    }

    public String getMessage() {
        return "wrapped (label: " + this.label + ", first: " + (this.first == null ? "null" : "Wrapped") + ")";
    }

    public String getLabel() {
        return this.label;
    }

    public @Nullable Wrapped getFirst() {
        return this.first;
    }

    public static final class Builder {
        @Nullable String label;

        public Builder label(String label) {
            this.label = label;
            return this;
        }

        @Nullable Wrapped first;
        boolean first__set;

        public Builder first(@Nullable Wrapped first) {
            first__set = true;
            this.first = first;
            return this;
        }

        public Wrapped build() {
            if (label == null || !first__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (label == null) {
                    _message.append(" label");
                }
                if (!first__set) {
                    _message.append(" first");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Wrapped(label, first);
        }
    }
}
