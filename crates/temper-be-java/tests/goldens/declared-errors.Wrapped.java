package declared_errors;

import java.util.List;
import temper.core.Nullable;

@SuppressWarnings("serial")
final class Wrapped extends DeclaredErrorsException {
    public final NotFound inner;
    public final DeclaredErrorsException any;
    public final @Nullable DeclaredErrorsException maybe;
    public final List<Integer> all;

    public Wrapped(NotFound inner, DeclaredErrorsException any, @Nullable DeclaredErrorsException maybe, List<Integer> all) {
        this.inner = inner;
        this.any = any;
        this.maybe = maybe;
        this.all = all;
    }

    public String getMessage() {
        return "wrapped (inner: NotFound, any: " + (this.any instanceof NotFound ? "NotFound" : this.any instanceof ConfigException ? "ConfigError" : this.any instanceof Retry ? "Retry" : this.any instanceof Range ? "Range" : this.any instanceof Wrapped ? "Wrapped" : this.any instanceof Unexpected ? "Unexpected" : this.any instanceof Labeled ? "Labeled" : this.any instanceof Detailed ? "Detailed" : "DeclaredErrorsError") + ", maybe: " + (this.maybe == null ? "null" : this.maybe instanceof NotFound ? "NotFound" : this.maybe instanceof ConfigException ? "ConfigError" : this.maybe instanceof Retry ? "Retry" : this.maybe instanceof Range ? "Range" : this.maybe instanceof Wrapped ? "Wrapped" : this.maybe instanceof Unexpected ? "Unexpected" : this.maybe instanceof Labeled ? "Labeled" : this.maybe instanceof Detailed ? "Detailed" : "DeclaredErrorsError") + ", all: List)";
    }

    public NotFound getInner() {
        return this.inner;
    }

    public DeclaredErrorsException getAny() {
        return this.any;
    }

    public @Nullable DeclaredErrorsException getMaybe() {
        return this.maybe;
    }

    public List<Integer> getAll() {
        return this.all;
    }

    public static final class Builder {
        @Nullable NotFound inner;

        public Builder inner(NotFound inner) {
            this.inner = inner;
            return this;
        }

        @Nullable DeclaredErrorsException any;

        public Builder any(DeclaredErrorsException any) {
            this.any = any;
            return this;
        }

        @Nullable DeclaredErrorsException maybe;
        boolean maybe__set;

        public Builder maybe(@Nullable DeclaredErrorsException maybe) {
            maybe__set = true;
            this.maybe = maybe;
            return this;
        }

        @Nullable List<Integer> all;

        public Builder all(List<Integer> all) {
            this.all = all;
            return this;
        }

        public Wrapped build() {
            if (inner == null || any == null || !maybe__set || all == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (inner == null) {
                    _message.append(" inner");
                }
                if (any == null) {
                    _message.append(" any");
                }
                if (!maybe__set) {
                    _message.append(" maybe");
                }
                if (all == null) {
                    _message.append(" all");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Wrapped(inner, any, maybe, all);
        }
    }
}
