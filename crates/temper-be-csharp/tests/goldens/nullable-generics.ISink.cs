namespace NullableGenerics;

internal interface ISink<T>
{
    void Put(T x);
}
