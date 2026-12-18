namespace PropertyMembers;

internal interface INamed
{
    string Name { get; }

    string Greet()
    {
        return GreetDefault(this);
    }

    protected static string GreetDefault(INamed @this)
    {
        return "Hi, " + @this.Name;
    }
}
