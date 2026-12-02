#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;

namespace TemperLang.Core
{
    /// <summary>
    /// The root of core's own declared errors, <see cref="MissingKey"/>,
    /// <see cref="ParseError"/>, <see cref="InvalidCodePoint"/>,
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
    public sealed class ParseError : CoreException
    {
        public ParseError(string message, Exception? cause = null)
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

    // Declared failures' causes. C# sets an exception's `InnerException`
    // only through its constructor, so a Temper `throw new X(…)` in a
    // handler calls an internal constructor of X's that takes the cause
    // too, which passes it down to `Exception`'s. Another library's
    // failure can't take one then: `WithCause` keeps its cause beside
    // it, for Temper's `cause` alone.
    public static partial class Core
    {
        // Causes of other libraries' failures made by a throw in a handler.
        static readonly ConditionalWeakTable<Exception, Exception> lateCauses =
            new ConditionalWeakTable<Exception, Exception>();

        /// <summary>
        /// <paramref name="failure"/>, with <paramref name="cause"/> as its
        /// cause, for a Temper <c>throw new</c> in a handler of a failure
        /// of another library, whose constructor that takes a cause is
        /// internal; made there, it has none yet. Its
        /// <see cref="Exception.InnerException"/> stays null; Temper's
        /// <c>cause</c> sees this one (<see cref="Cause"/>).
        /// </summary>
        public static T WithCause<T>(T failure, Exception cause)
            where T : Exception
        {
            lock (lateCauses)
            {
                lateCauses.Add(failure, cause);
            }
            return failure;
        }

        /// <summary>
        /// What was being handled where <paramref name="failure"/> was
        /// thrown: its inner exception, else a cause it took after it was
        /// made (<see cref="WithCause"/>). Temper's <c>Error.cause</c>, a
        /// host exception's too.
        /// </summary>
        public static Exception? Cause(Exception failure)
        {
            if (failure.InnerException != null)
            {
                return failure.InnerException;
            }
            lock (lateCauses)
            {
                return lateCauses.TryGetValue(failure, out var cause) ? cause : null;
            }
        }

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
