package functions;

@FunctionalInterface
interface Tagged<T> {
    int apply(int x);
}
