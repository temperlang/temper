using TemperLang.Core;

namespace NullableGenerics;

internal class Cell<U>
{
    private readonly U item;
    private readonly Optional<U> spare;

    public Cell(U item, Optional<U> spare)
    {
        this.item = item;
        this.spare = spare;
    }

    public U Item
    {
        get
        {
            return this.item;
        }
    }

    public Optional<U> Spare
    {
        get
        {
            return this.spare;
        }
    }
}
