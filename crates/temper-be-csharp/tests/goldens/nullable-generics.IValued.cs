namespace NullableGenerics;

internal interface IValued<T>
{
    T Value { get; }
}
