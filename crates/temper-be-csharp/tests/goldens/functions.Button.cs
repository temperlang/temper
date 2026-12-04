using System.Globalization;
using Counter = System.Func<int>;

namespace Functions;

internal class Button
{
    private readonly string label;
    private readonly Counter onPress;

    /// <param name="onPress"><c>Counter</c>: called with nothing.</param>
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

    /// <value><c>Counter</c>: called with nothing.</value>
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
