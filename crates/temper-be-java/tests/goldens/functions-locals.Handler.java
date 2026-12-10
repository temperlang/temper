package locals;

@FunctionalInterface
interface Handler<T> {
    void apply(T item);
}
