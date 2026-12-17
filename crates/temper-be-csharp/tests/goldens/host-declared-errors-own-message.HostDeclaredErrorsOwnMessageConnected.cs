namespace HostDeclaredErrorsOwnMessage
{
    // A specification: `NotFound` is the library's own error class, in
    // its namespace, as the C# backend names it.
    static class HostDeclaredErrorsOwnMessageConnected
    {
        internal static int HostLookup(string key)
        {
            if (key == "a")
            {
                return 1;
            }
            throw new NotFound(key);
        }
    }
}
