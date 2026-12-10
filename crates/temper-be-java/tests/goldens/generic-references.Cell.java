package generic_references;

final class Cell<T> {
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
