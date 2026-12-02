#nullable enable

using System;
using System.Runtime.ExceptionServices;

namespace TemperLang.Core
{
    /// <summary>
    /// The root of core's own declared errors, <see cref="MissingKey"/>,
    /// <see cref="ParseException"/>, <see cref="InvalidCodePoint"/>,
    /// <see cref="BrokenPromise"/>, and <see cref="BrokenGenerator"/>, as
    /// each library's roots are its errors' (Temper's <c>CoreError</c>).
    /// Core's <c>Error</c>, any error, is <see cref="Exception"/>.
    /// </summary>
    public abstract class CoreException : Exception
    {
        private protected CoreException(string message, Exception? cause)
            : base(message, cause)
        {
        }
    }

    /// <summary>
    /// What a map's <c>get</c> throws for a key it doesn't have. It has no
    /// fields, and its message doesn't repeat the key, which may be large
    /// or secret.
    /// </summary>
    public sealed class MissingKey : CoreException
    {
        public MissingKey(Exception? cause = null)
            : base("missing key", cause)
        {
        }
    }

    /// <summary>
    /// What a conversion throws for a value it can't convert. Its message
    /// says what was wanted, as <c>invalid Int32</c>, without repeating the
    /// input.
    /// </summary>
    public sealed class ParseException : CoreException
    {
        public ParseException(string message, Exception? cause = null)
            : base(message, cause)
        {
        }
    }

    /// <summary>
    /// What making a string from a code point throws for one that isn't a
    /// Unicode scalar value.
    /// </summary>
    public sealed class InvalidCodePoint : CoreException
    {
        public InvalidCodePoint(Exception? cause = null)
            : base("invalid code point", cause)
        {
        }
    }

    /// <summary>
    /// What awaiting a broken promise throws. It has no fields: a broken
    /// promise doesn't say why.
    /// </summary>
    public sealed class BrokenPromise : CoreException
    {
        public BrokenPromise(Exception? cause = null)
            : base("broken promise", cause)
        {
        }
    }

    /// <summary>
    /// What a generator's <c>next()</c> throws when its body throws an
    /// error, which is its cause; the generator is done after.
    /// It has no fields.
    /// </summary>
    public sealed class BrokenGenerator : CoreException
    {
        public BrokenGenerator(Exception? cause = null)
            : base("broken generator", cause)
        {
        }
    }

    public static partial class Core
    {
        /// <summary>
        /// Throws an error, as an expression: Temper's <c>throw</c> where
        /// C# needs a value, keeping the stack trace of one thrown before
        /// (<see cref="Rethrow"/>).
        /// </summary>
        public static T ThrowError<T>(Exception error) => throw Rethrow(error);

        /// <summary>
        /// Throws an error thrown before again, keeping its stack trace,
        /// which <c>throw e;</c> would reset (CA2200). Written
        /// <c>throw Core.Rethrow(e);</c>, as C# needs a <c>throw</c> to see
        /// the code stop there; it never returns.
        /// </summary>
        public static Exception Rethrow(Exception error)
        {
            ExceptionDispatchInfo.Capture(error).Throw();
            return error;
        }
    }
}
