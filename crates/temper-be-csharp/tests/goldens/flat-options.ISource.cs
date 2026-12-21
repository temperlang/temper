namespace FlatOptions;

public interface ISource<V>
    where V : Named
{
    V? Get();

    string Put(V? v)
    {
        return PutDefault(this, v);
    }

    protected static string PutDefault(ISource<V> @this, V? v)
    {
        if (v != null)
        {
            return v.Name;
        }
        else
        {
            return "none";
        }
    }
}
