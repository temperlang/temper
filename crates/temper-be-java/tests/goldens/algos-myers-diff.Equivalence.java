package myers_diff;

@FunctionalInterface
public interface Equivalence<T> {
    boolean apply(T a, T b);
}
