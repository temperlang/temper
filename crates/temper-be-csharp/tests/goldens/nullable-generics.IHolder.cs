namespace NullableGenerics;

internal interface IHolder<T>
{
    T Get();

    string Name()
    {
        return NameDefault(this);
    }

    protected static string NameDefault(IHolder<T> @this)
    {
        return "h";
    }
}
