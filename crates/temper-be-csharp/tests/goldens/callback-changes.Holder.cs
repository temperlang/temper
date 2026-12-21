using Hook = System.Action;

namespace CallbackChanges;

internal class Holder
{
    private Hook onPress;

    /// <param name="onPress"><c>void Hook()</c></param>
    public Holder(Hook onPress)
    {
        this.onPress = onPress;
    }

    /// <value><c>void Hook()</c></value>
    public Hook OnPress
    {
        get
        {
            return this.onPress;
        }
        set
        {
            this.onPress = value;
        }
    }

    public void Press()
    {
        this.onPress();
    }
}
