package declared_errors;

@SuppressWarnings("serial")
final class Labeled extends DeclaredErrorsException {
    public final int code;

    public Labeled(int code) {
        this.code = code;
    }

    public String toString() {
        return "labeled " + this.code;
    }

    public String getMessage() {
        return "labeled (code: " + this.code + ")";
    }

    public int getCode() {
        return this.code;
    }
}
