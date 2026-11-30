using System;
using System.Threading.Tasks;

namespace HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanic
{
    static class HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicConnected
    {
        internal static int HostFails(int n)
        {
            throw new InvalidOperationException("host io failed", new ArgumentException("disk full"));
        }

        internal static Task<int> HostBroken()
        {
            return Task.FromException<int>(new InvalidOperationException("host promise broken"));
        }
    }
}
