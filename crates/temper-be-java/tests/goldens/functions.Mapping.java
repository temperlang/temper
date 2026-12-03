package functions;

@FunctionalInterface
interface Mapping<A, B> {
    B apply(A a);
}
