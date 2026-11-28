using System;

namespace HostExceptions
{
    static class HostExceptionsConnected
    {
        internal static int HostFails(int n)
        {
            throw new InvalidOperationException("host io failed", new ArgumentException("disk full"));
        }
    }
}
