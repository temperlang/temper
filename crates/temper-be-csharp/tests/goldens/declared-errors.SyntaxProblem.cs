using System;

namespace DeclaredErrors;

internal abstract class SyntaxProblem : DeclaredErrorsException
{
    private protected SyntaxProblem(Exception? cause)
        : base(cause)
    {
    }
}
