using TemperLang.Core;

namespace NullableGenerics;

public class Cell<V>
{
    private Optional<V> held;

    public Cell(Optional<V> held)
    {
        this.held = held;
    }

    public Optional<V> Held
    {
        get
        {
            return this.held;
        }
        set
        {
            this.held = value;
        }
    }
}
