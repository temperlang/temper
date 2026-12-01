using TemperLang.Core;

namespace PanicCausesPanicOnEveryBranch;

public static class PanicCausesPanicOnEveryBranchGlobal
{
    internal static int? Positive(int n)
    {
        if (n <= 0)
        {
            return null;
        }
        return n;
    }

    static PanicCausesPanicOnEveryBranchGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("PanicCausesPanicOnEveryBranch");
        console.Log("before");
        int k;
        int? subject = Positive(1);
        k = subject == null ? 0 : subject.Value;
        if (k > 0)
        {
            throw Core.Panic("panic");
        }
        else
        {
            {
                int? subject2 = Positive(-1);
                if (subject2 == null)
                {
                    throw Core.Panic("panic");
                }
            }
            throw Core.Panic("panic");
        }
    }
}
