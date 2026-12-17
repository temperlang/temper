namespace Modules;

public interface IOn<T>
{
    string Apply(T f);
}
