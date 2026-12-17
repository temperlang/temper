using System.Collections.Generic;
using TemperLang.Core;

namespace NullableGenerics;

public interface IPile<T>
{
    IReadOnlyList<Optional<T>> All();
}
