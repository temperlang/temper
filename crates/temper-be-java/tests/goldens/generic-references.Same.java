package generic_references;

@FunctionalInterface
interface Same<T> {
    T apply(T x);
}
