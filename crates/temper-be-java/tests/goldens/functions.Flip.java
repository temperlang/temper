package functions;

@FunctionalInterface
interface Flip<A, B> {
    A apply(B b);
}
