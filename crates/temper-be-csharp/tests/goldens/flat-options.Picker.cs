using TemperLang.Core;

namespace FlatOptions;

internal class Picker
{
    public Picker()
    {
    }

    public Optional<V> Pick<V>(Optional<V> a, Optional<V> b)
    {
        if (a.HasValue)
        {
            return a;
        }
        else
        {
            return b;
        }
    }
}
