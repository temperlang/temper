package as_values;

final class DelayedFunction {
    private final StringSink f;

    public DelayedFunction(StringSink f) {
        this.f = f;
    }

    public void callIt() {
        this.f.apply("from a method");
    }
}
