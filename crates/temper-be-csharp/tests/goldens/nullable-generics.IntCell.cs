using TemperLang.Core;

namespace NullableGenerics;

internal class IntCell : IValued<Optional<int>>
{
    private readonly int? value;

    public IntCell(int? value)
    {
        this.value = value;
    }

    public int? Value
    {
        get
        {
            return this.value;
        }
    }

    Optional<int> IValued<Optional<int>>.Value
    {
        get
        {
            return Optional.Of<int>(this.Value);
        }
    }
}
