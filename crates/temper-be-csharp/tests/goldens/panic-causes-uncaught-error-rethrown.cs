using TemperLang.Core;

namespace PanicCausesUncaughtErrorRethrown;

public static class PanicCausesUncaughtErrorRethrownGlobal
{
    /// <exception cref="NotPositive">Where it fails with NotPositive.</exception>
    internal static int Positive(int n)
    {
        if (n <= 0)
        {
            throw new NotPositive(n);
        }
        return n;
    }

    /// <exception cref="NotPositive">Where it fails with NotPositive.</exception>
    internal static int Zero()
    {
        throw new NotPositive(0);
    }

    /// <exception cref="NotPositive">Where it fails with NotPositive.</exception>
    internal static int Again(int n)
    {
        try
        {
            return Positive(n);
        }
        catch (NotPositive e)
        {
            try
            {
                return Zero();
            }
            catch (NotPositive)
            {
                throw Core.Rethrow(e);
            }
        }
    }

    /// <exception cref="NotPositive">Where it fails with NotPositive.</exception>
    internal static int Twice(int n)
    {
        try
        {
            return Again(n);
        }
        catch (NotPositive)
        {
            throw;
        }
    }

    static PanicCausesUncaughtErrorRethrownGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("PanicCausesUncaughtErrorRethrown");
        console.Log("before");
        Twice(-1);
        console.Log("after");
    }
}
