namespace FlatOptions;

public class Crate : ITitled, ISized
{
    public Crate()
    {
    }

    public string Title()
    {
        return "crate";
    }

    public int Size()
    {
        return 3;
    }
}
