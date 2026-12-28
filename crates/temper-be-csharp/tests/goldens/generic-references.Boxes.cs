namespace GenericReferences;

internal class Boxes
{
    public Boxes()
    {
    }

    public static Box<U> Wrap<U>(U x)
    {
        return new Box<U>(x);
    }
}
