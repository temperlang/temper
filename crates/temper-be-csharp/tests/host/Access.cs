// Host code showing, by reflection, the access of the generated
// `Libraries` library's private constructors, for `functional.rs`'s
// `runs`: none is public, `Spelled`'s is `private`, as only its class
// calls it, and the rest are `internal` (`IsAssembly`), as a static field,
// a class declared in a static method, and a static field's function
// literal call them. It prints a line per class, which the test compares
// with what it expects. csc compiles it with nullable reference types and
// warnings as errors.

using System;
using System.Linq;
using System.Reflection;

static class Access
{
    static void Main()
    {
        foreach (var type in new[] {
            typeof(Libraries.Casing), typeof(Libraries.Loud),
            typeof(Libraries.Penned), typeof(Libraries.Spelled) })
        {
            var ctor = type.GetConstructors(BindingFlags.NonPublic | BindingFlags.Instance).Single();
            var parameter = ctor.GetParameters().Single().ParameterType.Name;
            var access = ctor.IsPrivate ? "private" : ctor.IsAssembly ? "internal" : "other";
            Console.WriteLine($"{type.Name}({parameter}) {access}, public {type.GetConstructors().Length}");
        }
    }
}
