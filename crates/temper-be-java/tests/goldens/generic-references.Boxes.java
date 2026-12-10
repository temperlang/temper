package generic_references;

final class Boxes {
    public Boxes() {}

    public static <U> Box<U> wrap(U x) {
        return new Box<U>(x);
    }
}
