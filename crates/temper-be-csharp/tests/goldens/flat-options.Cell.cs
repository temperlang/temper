using TemperLang.Core;

namespace FlatOptions;

internal class Cell<V>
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

    public Optional<V> Swap(Optional<V> v)
    {
        Optional<V> old = this.held;
        this.held = v;
        return old;
    }
}
