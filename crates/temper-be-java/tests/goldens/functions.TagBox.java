package functions;

final class TagBox {
    public TagBox() {}

    public <T> int run(Tagged<T> t) {
        return t.apply(2);
    }
}
