namespace Functions;

internal class Dog : INamed
{
    private readonly string name;

    public Dog(string name)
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
}
