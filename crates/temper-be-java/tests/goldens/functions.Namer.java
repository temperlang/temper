package functions;

@FunctionalInterface
interface Namer<T extends Named> {
    String apply(T x);
}
