package declared_errors;

import temper.core.Nullable;

@SuppressWarnings("serial")
final class Unexpected extends SyntaxProblem {
    public final int offset;
    public final String message;

    public Unexpected(int offset, String message) {
        this.offset = offset;
        this.message = message;
    }

    public int getOffset() {
        return this.offset;
    }

    public String getMessage() {
        return this.message;
    }

    public static final class Builder {
        int offset;
        boolean offset__set;

        public Builder offset(int offset) {
            offset__set = true;
            this.offset = offset;
            return this;
        }

        @Nullable String message;

        public Builder message(String message) {
            this.message = message;
            return this;
        }

        public Unexpected build() {
            if (!offset__set || message == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!offset__set) {
                    _message.append(" offset");
                }
                if (message == null) {
                    _message.append(" message");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Unexpected(offset, message);
        }
    }
}
