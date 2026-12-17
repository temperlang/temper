package error_causes;

@SuppressWarnings("serial")
public final class NotFound extends ErrorCausesException {
    public final String key;

    public NotFound(String key) {
        this.key = key;
    }

    public String getMessage() {
        return "not found (key: " + this.key + ")";
    }

    public String getKey() {
        return this.key;
    }
}
