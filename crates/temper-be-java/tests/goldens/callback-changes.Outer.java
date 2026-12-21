package callback_changes;

final class Outer {
    public final Wrapped inner;

    public Outer(Wrapped inner) {
        this.inner = inner;
    }

    public Wrapped getInner() {
        return this.inner;
    }
}
