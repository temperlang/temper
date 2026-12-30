using Modules.Core;
using Modules.State;
using System.Globalization;

namespace Modules.Garage;

public static class GarageGlobal
{
    internal static string Kind(IEngine engine)
    {
        if (engine is Diesel)
        {
            return "diesel " + ((Diesel)engine).N.ToString(CultureInfo.InvariantCulture);
        }
        else
        {
            return "other";
        }
    }

    public static string Garage()
    {
        Ratio parts = new Ratio(1, 2);
        global::Modules.State.State state = new global::Modules.State.State(3);
        return string.Create(CultureInfo.InvariantCulture, $"{Kind(new Diesel(StateGlobal.FirstId + 1))} parts {parts.D} state {state.Id}");
    }
}
