package error_causes;

@SuppressWarnings("serial")
final class Second extends ErrorCausesException {
    public Second() {}

    public String getMessage() {
        return "second";
    }
}
