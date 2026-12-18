using System.Globalization;

namespace Functions;

using Counter = System.Func<int>;

internal class Button
{
    private readonly string label;
    private readonly Counter onPress;

    /// <param name="onPress"><c>int Counter()</c></param>
    public Button(string label, Counter onPress)
    {
        this.label = label;
        this.onPress = onPress;
    }

    public string Label
    {
        get
        {
            return this.label;
        }
    }

    /// <value><c>int Counter()</c></value>
    public Counter OnPress
    {
        get
        {
            return this.onPress;
        }
    }

    public string Press()
    {
        return this.label + " " + this.onPress().ToString(CultureInfo.InvariantCulture);
    }
}
