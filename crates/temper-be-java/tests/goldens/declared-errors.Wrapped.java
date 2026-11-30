package declared_errors;

import java.util.List;

@SuppressWarnings("serial")
final class Wrapped extends DeclaredErrorsException {
    public final NotFound inner;
    public final List<Integer> all;

    public Wrapped(NotFound inner, List<Integer> all) {
        this.inner = inner;
        this.all = all;
    }

    public String getMessage() {
        return "wrapped (inner: NotFound, all: List)";
    }

    public NotFound getInner() {
        return this.inner;
    }

    public List<Integer> getAll() {
        return this.all;
    }

    public static final class Builder {
        NotFound inner;

        public Builder inner(NotFound inner) {
            this.inner = inner;
            return this;
        }

        List<Integer> all;

        public Builder all(List<Integer> all) {
            this.all = all;
            return this;
        }

        public Wrapped build() {
            if (inner == null || all == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (inner == null) {
                    _message.append(" inner");
                }
                if (all == null) {
                    _message.append(" all");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Wrapped(inner, all);
        }
    }
}
