package error_causes;

@SuppressWarnings("serial")
final class First extends ErrorCausesException {
    public final int n;

    public First(int n) {
        this.n = n;
    }

    public String getMessage() {
        return "first (n: " + this.n + ")";
    }

    public int getN() {
        return this.n;
    }
}
