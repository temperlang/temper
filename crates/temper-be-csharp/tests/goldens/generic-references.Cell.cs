namespace GenericReferences;

internal class Cell<T>
{
    private T value;

    public Cell(T value)
    {
        this.value = value;
    }

    public T Value
    {
        get
        {
            return this.value;
        }
        set
        {
            this.value = value;
        }
    }
}
