package error_causes;

import temper.core.Nullable;

@SuppressWarnings("serial")
public final class Retry extends ErrorCausesException {
    public final String reason;
    public final int tries;

    public Retry(String cause, @Nullable Integer tries) {
        int tries2 = tries != null ? tries : 1;
        this.reason = "retry " + cause;
        this.tries = tries2;
    }

    public Retry(String cause) {
        this(cause, null);
    }

    public String getMessage() {
        return "retry (reason: " + this.reason + ", tries: " + this.tries + ")";
    }

    public String getReason() {
        return this.reason;
    }

    public int getTries() {
        return this.tries;
    }

    public static final class Builder {
        @Nullable String cause;

        public Builder cause(String cause) {
            this.cause = cause;
            return this;
        }

        @Nullable Integer tries;

        public Builder tries(@Nullable Integer tries) {
            this.tries = tries;
            return this;
        }

        public Retry build() {
            if (cause == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (cause == null) {
                    _message.append(" cause");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Retry(cause, tries);
        }
    }
}
