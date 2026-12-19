namespace Libraries;

internal class Shout
{
    private readonly string name;

    public Shout(string name)
    {
        this.name = name;
    }

    public string Name
    {
        get
        {
            return this.name;
        }
    }

    public Casing Casing()
    {
        return new Casing(this.name + "!");
    }
}
