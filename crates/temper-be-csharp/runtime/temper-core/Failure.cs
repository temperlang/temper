#nullable enable

using System;
using System.Runtime.CompilerServices;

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
    // too, which passes it down to `Exception`'s. A failure made before
    // and thrown in a handler, or another library's, can't take one
    // then: `WithCause` keeps its cause beside it, for Temper's `cause`
    // alone.
    public static partial class Core
    {
        // Causes of failures thrown in a handler after they were made.
        static readonly ConditionalWeakTable<Exception, Exception> lateCauses =
            new ConditionalWeakTable<Exception, Exception>();

        /// <summary>
        /// <paramref name="failure"/>, with <paramref name="cause"/> as its
        /// cause, for a Temper <c>throw</c> in a handler of a failure made
        /// before, or made by another library, whose constructor that
        /// takes a cause is internal, unless it has a cause already: a failure thrown again
        /// keeps the cause it was first thrown with, and never becomes its
        /// own, nor its cause's. Its <see cref="Exception.InnerException"/>
        /// stays as it was; Temper's <c>cause</c> sees this one
        /// (<see cref="Cause"/>).
        /// </summary>
        public static T WithCause<T>(T failure, Exception cause)
            where T : Exception
        {
            if (failure.InnerException != null)
            {
                return failure;
            }
            lock (lateCauses)
            {
                if (lateCauses.TryGetValue(failure, out _))
                {
                    return failure;
                }
                for (Exception? c = cause; c != null; c = Cause(c))
                {
                    if (ReferenceEquals(c, failure))
                    {
                        return failure;
                    }
                }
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
        /// C# needs a value.
        /// </summary>
        public static T ThrowError<T>(Exception error) => throw error;

        /// <summary>
        /// Whether <paramref name="e"/> is an error, any exception but a
        /// <see cref="Panic"/> or a test framework's failure: what a
        /// handler of core's <c>Error</c> itself catches.
        /// </summary>
        public static bool IsError(Exception e) => !(e is Panic) && !IsTestFailure(e);
    }
}
