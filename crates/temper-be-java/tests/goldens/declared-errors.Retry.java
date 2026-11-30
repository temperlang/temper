package declared_errors;

@SuppressWarnings("serial")
final class Retry extends DeclaredErrorsException {
    public final int status;
    public final boolean again;

    public Retry(int status, boolean again) {
        this.status = status;
        this.again = again;
    }

    public String getMessage() {
        return "retry (status: " + this.status + ", again: " + this.again + ")";
    }

    public int getStatus() {
        return this.status;
    }

    public boolean isAgain() {
        return this.again;
    }

    public static final class Builder {
        int status;
        boolean status__set;

        public Builder status(int status) {
            status__set = true;
            this.status = status;
            return this;
        }

        boolean again;
        boolean again__set;

        public Builder again(boolean again) {
            again__set = true;
            this.again = again;
            return this;
        }

        public Retry build() {
            if (!status__set || !again__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!status__set) {
                    _message.append(" status");
                }
                if (!again__set) {
                    _message.append(" again");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Retry(status, again);
        }
    }
}
