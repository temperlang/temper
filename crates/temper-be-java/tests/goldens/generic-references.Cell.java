package generic_references;

import temper.core.Nullable;

final class Cell<T extends @Nullable Object> {
    public T value;

    public Cell(T value) {
        this.value = value;
    }

    public T getValue() {
        return this.value;
    }

    public void setValue(T newValue) {
        this.value = newValue;
    }
}
