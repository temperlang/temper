using TemperLang.Core;

namespace NullableGenerics;

internal class Perch<U>
{
    private Optional<U> held;

    public Perch(Optional<U> held)
    {
        this.held = held;
    }

    public Optional<U> Held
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
