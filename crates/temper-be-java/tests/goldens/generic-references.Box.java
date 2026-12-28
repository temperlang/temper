package generic_references;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.Map.Entry;
import java.util.function.Function;
import temper.core.Nullable;

final class Box<T extends @Nullable Object> {
    public final T value;

    public Box(T value) {
        this.value = value;
    }

    public <U extends @Nullable Object> Entry<T, U> pairWith(U other) {
        return new SimpleImmutableEntry<T, U>(this.value, other);
    }

    public <R extends @Nullable Object> Box<R> mapped(Function<T, R> f) {
        return new Box<R>(f.apply(this.value));
    }

    public Function<T, T> selfMapper() {
        return item -> GenericReferencesGlobal.identity(item);
    }

    public <U extends @Nullable Object> Function<U, Entry<T, U>> pairer() {
        return item -> this.pairWith(item);
    }

    public T getValue() {
        return this.value;
    }
}
