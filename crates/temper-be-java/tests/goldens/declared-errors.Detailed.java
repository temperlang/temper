package declared_errors;

import temper.core.Nullable;

@SuppressWarnings("serial")
final class Detailed extends DeclaredErrorsException {
    public final int data;
    public final String source;
    public final String stackTrace_;
    public final String helpLink;

    public Detailed(int data, String source, String stackTrace, String helpLink) {
        this.data = data;
        this.source = source;
        this.stackTrace_ = stackTrace;
        this.helpLink = helpLink;
    }

    public String getCause_() {
        return this.source + ":" + this.data;
    }

    public String getMessage() {
        return "detailed (data: " + this.data + ", source: " + this.source + ", stackTrace: " + this.stackTrace_ + ", helpLink: " + this.helpLink + ")";
    }

    public int getData() {
        return this.data;
    }

    public String getSource() {
        return this.source;
    }

    public String getStackTrace_() {
        return this.stackTrace_;
    }

    public String getHelpLink() {
        return this.helpLink;
    }

    public static final class Builder {
        int data;
        boolean data__set;

        public Builder data(int data) {
            data__set = true;
            this.data = data;
            return this;
        }

        @Nullable String source;

        public Builder source(String source) {
            this.source = source;
            return this;
        }

        @Nullable String stackTrace;

        public Builder stackTrace(String stackTrace) {
            this.stackTrace = stackTrace;
            return this;
        }

        @Nullable String helpLink;

        public Builder helpLink(String helpLink) {
            this.helpLink = helpLink;
            return this;
        }

        public Detailed build() {
            if (!data__set || source == null || stackTrace == null || helpLink == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!data__set) {
                    _message.append(" data");
                }
                if (source == null) {
                    _message.append(" source");
                }
                if (stackTrace == null) {
                    _message.append(" stackTrace");
                }
                if (helpLink == null) {
                    _message.append(" helpLink");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Detailed(data, source, stackTrace, helpLink);
        }
    }
}
