using TemperLang.Core;

namespace NullableGenerics;

internal class IntSink : ISink<Optional<int>>
{
    private int? last;

    public IntSink()
    {
        this.last = 0;
    }

    public int? Last
    {
        get
        {
            return this.last;
        }
        set
        {
            this.last = value;
        }
    }

    public void Put(int? x)
    {
        this.last = x;
    }

    void ISink<Optional<int>>.Put(Optional<int> x)
    {
        this.Put(Optional.ToNullable<int>(x));
    }
}
