using System;

namespace Locals;

internal class Trio<T>
{
    private readonly T a;
    private readonly T b;
    private readonly T c;

    public Trio(T a, T b, T c)
    {
        this.a = a;
        this.b = b;
        this.c = c;
    }

    public T A
    {
        get
        {
            return this.a;
        }
    }

    public T B
    {
        get
        {
            return this.b;
        }
    }

    public T C
    {
        get
        {
            return this.c;
        }
    }

    public T Last()
    {
        Func<T, T, T, T> pick = (T x, T y, T z) => z;
        return pick(this.a, this.b, this.c);
    }
}
