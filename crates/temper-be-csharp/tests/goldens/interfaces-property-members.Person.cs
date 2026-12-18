namespace PropertyMembers;

internal class Person : INamed
{
    private readonly string name;

    public Person(string name)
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

    public string Greet()
    {
        return INamed.GreetDefault(this);
    }
}
