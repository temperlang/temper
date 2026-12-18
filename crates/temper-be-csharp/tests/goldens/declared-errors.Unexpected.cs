using System;

namespace DeclaredErrors;

internal sealed class Unexpected : SyntaxProblem
{
    private readonly int offset;
    private readonly string message;

    public Unexpected(int offset, string message, Exception? cause = null)
        : base(cause)
    {
        this.offset = offset;
        this.message = message;
    }

    public int Offset
    {
        get
        {
            return this.offset;
        }
    }

    public override string Message
    {
        get
        {
            return this.message;
        }
    }
}
