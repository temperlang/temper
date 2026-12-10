package generic_references;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.Map.Entry;
import java.util.function.Function;

final class Box<T> {
    public final T value;

    public Box(T value) {
        this.value = value;
    }

    public <U> Entry<T, U> pairWith(U other) {
        return new SimpleImmutableEntry<T, U>(this.value, other);
    }

    public <R> Box<R> mapped(Function<T, R> f) {
        return new Box<R>(f.apply(this.value));
    }

    public Function<T, T> selfMapper() {
        return item -> GenericReferencesGlobal.identity(item);
    }

    public <U> Function<U, Entry<T, U>> pairer() {
        return item -> this.pairWith(item);
    }

    public T getValue() {
        return this.value;
    }
}
