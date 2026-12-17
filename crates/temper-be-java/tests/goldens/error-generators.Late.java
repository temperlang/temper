package error_generators;

@SuppressWarnings("serial")
final class Late extends ErrorGeneratorsException {
    public Late() {}

    public String getMessage() {
        return "late";
    }
}
