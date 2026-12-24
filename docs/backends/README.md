# Target languages

Temper translates to other programming languages through *backends*,
one per target language. Each backend:

- translates Temper to the target language's source,
- writes source files, source maps where the language has them, and
  package files (a `.csproj`, a `pom.xml`, a `package.json`, …) under
  `temper.out/BACKEND/LIBRARY/`, and
- runs the translated tests with the language's own tools, keeping
  their builds in `temper.out/BACKEND` so the next run rebuilds only
  what changed (`--clean` for a fresh build;
  [the command line](../tools/cli.md#test)).

Each backend has an ID, which the `-b` (`--backend`) flag of
`temper build` and `temper test` takes ([the command line](../tools/cli.md)).
By default, `temper build` builds C#, Java, JavaScript, Lua, Python,
and Rust; C++ is built when asked for (`-b cpp`).

| Language | ID | Targets | Package | Tests run with |
|---|---|---|---|---|
| [C++](#c-cpp) | `cpp` | C++14 (C++20 for `co_await`) | a CMake project | its own test program |
| [C#](#c-csharp) | `csharp` | .NET 6 (`net6.0`) | a `.csproj` | MSTest |
| [Java](#java-java) | `java` | Java 17 | a Maven `pom.xml` | JUnit 5 |
| [JavaScript](#javascript-js) | `js` | ES modules, with JSDoc types for TypeScript | a `package.json` | Mocha |
| [Lua](#lua-lua) | `lua` | Lua 5.1 and later, and LuaJIT | a rockspec | LuaUnit |
| [Python](#python-py) | `py` | Python 3.11 and later | a `pyproject.toml` | `unittest` |
| [Rust](#rust-rust) | `rust` | Rust 1.71.1 and later, edition 2021 | a crate | `cargo test` |

Each library's package has the version its `config.temper.md` gives,
and depends on Temper's runtime for its language, `temper-core`, and on
`std` if it imports std, at exactly the compiler's version (`temper
version`), in each ecosystem's spelling: `0.7.0-alpha.0.123` (a dev
build, 123 commits after the last release) for npm, Cargo, NuGet, and
Maven, `0.7.0.dev123` for Python, and `0.7.0.alpha.0.123-1` for
LuaRocks. `temper build` writes both beside the library, in
`temper.out/BACKEND/`. They aren't on package registries yet; each
[release](https://github.com/temperlang/temper/releases) carries
them, packed as each registry takes them, for installing by hand.

How each backend is built, and what it chooses for failure, null,
naming, and order of evaluation, is in
[how the compiler works: backends](../internals/06-backends.md) and its
[per-backend table](../internals/detail/06-backends.md#per-backend-choices).
Getting started with each language is in the
[getting started guide](../guide/getting-started.md).

> **Note:** Temper's earlier releases also have `java8`, `mypyc`, and
> `data` backends, and an experimental `cppv`; they aren't available
> yet ([inconsistencies](../inconsistencies.md#i4-backends-not-available-yet)).

## Configuration

Each backend has a config class for its own settings, which a
library's `config.temper.md` sets in an object of that class, exported
under the backend's ID, the object taking its class from the declared
type, as any object literal does:

```temper
export let java: JavaConfig = {
  package: "com.example.geometry",
  dependencies: ["org.roaringbitmap:RoaringBitmap:1.6.20"],
};
```

`{ class: JavaConfig, … }` or `new JavaConfig(…)` names the class too.
Each setting is unset by default. A config is ordinary Temper, which
`temper` type-checks and runs, so values may be computed; a setting the
class doesn't have or a value of another type is an ordinary error,
and a class set twice, or under another backend's name, is a config
error. A config can't import anything yet, and it runs with a small
budget of steps, where each byte it makes takes a step too, so a
runaway config fails quickly; what's left when the budget runs out
doesn't run, which is an error too. A build of `temper` without some
backend leaves out that backend's config, unchecked.

Each backend checks the forms of its own settings. Names are spelled
as each language's tools allow, ASCII only: C#
namespaces and Java packages are identifiers joined by `.`; Maven IDs
and NuGet IDs are letters, digits, `.`, `_`, and `-`; npm names are
those and `~`, maybe under an `@scope/`; PyPI names are letters,
digits, `.`, `_`, and `-`, ending in a letter or digit; and crate names
are letters, digits, `_`, and `-`, starting with a letter. Each starts
with a letter or digit and has no `..`, so a name never leaves its
directory or breaks out of a package file.

`dependencies` lists packages that the library's host code (its
`@connected` classes and functions) uses, in the language's own
registry's spelling, names as above and versions plain: an exact
version, or for npm, NuGet, and PyPI a simple wildcard or range
(`^1.2.0`, `~1.2`, `1.*`), but no URLs, paths, ranges with spaces or
brackets, extras, or tool options. They go in the package files, and
`temper test` and `temper run` fetch them with the language's tools:
pip and npm into `temper.out/py/.deps` and `temper.out/js/.deps`, and
Cargo, Maven, and NuGet into their usual caches in your home directory.
They come from the public registries (PyPI, npm, crates.io, Maven
Central, and NuGet) with the tools' defaults, so pip and npm may run a
package's install scripts. A package listed twice, or one that a
library of the build, std, or `temper-core` is, is a config error, as
are two libraries whose packages share a name, ignoring case (a Python
project, an npm package, a crate, a Java package or Maven artifact, or
a C# namespace).
[Library configuration](../guide/tutorial/04-modules-and-libraries.md#library-configuration)
has a whole config file.

<!-- Generated from each backend's config class by crates/temper-driver/tests/config_classes.rs. -->
| Class | Export | Property | Type | Sets |
|---|---|---|---|---|
| `CppConfig` | `cpp` | | | Nothing yet |
| `CSharpConfig` | `csharp` | `rootNamespace` | `String` | The root namespace, which also names the project, the assembly, and the NuGet package ID; else the library's name in Pascal case. |
|  |  | `dependencies` | `List<String>` | NuGet packages that the library's host code uses, each `"Name:version"`. |
| `JavaConfig` | `java` | `name` | `String` | The library's Java name, which the package and the Maven artifact ID default to; else the library's name. |
|  |  | `package` | `String` | The Java package, as `com.example.geometry`; else the Java name, as a package. |
|  |  | `group` | `String` | The Maven group ID; else the package. |
|  |  | `artifact` | `String` | The Maven artifact ID; else the Java name. |
|  |  | `dependencies` | `List<String>` | Maven packages that the library's host code uses, each `"group:artifact:version"`. |
| `JsConfig` | `js` | `name` | `String` | The npm package's name, which code that uses the library imports, as `@example/geometry`; else the library's name. |
|  |  | `dependencies` | `List<String>` | npm packages that the library's host code uses, each `"name@version"`, as `"@scope/name@^1.0.0"`. |
| `LuaConfig` | `lua` | | | Nothing yet |
| `PyConfig` | `py` | `name` | `String` | The Python project's name, which, as a Python name, also names its package; else the library's name. |
|  |  | `dependencies` | `List<String>` | PyPI packages that the library's host code uses, each `"name==version"`. |
| `RustConfig` | `rust` | `name` | `String` | The crate's name, which code that uses the library names with `_` for `-`; else the library's name. |
|  |  | `dependencies` | `List<String>` | Crates that the library's host code uses, each `"name@version"`, for exactly that version. |
<!-- End of generated table. -->

## C++ (`cpp`)

Translates Temper to C++14: a header and a source file per module
(`LIBRARY/init.hpp` and `init.cpp`), a `main.cpp` that runs the
library, and a CMake project. Objects are `std::shared_ptr`s, and a
library's namespace is its name. A class's static properties are read
through accessor functions (`Rect::unit()`), read-only.

A `@fun` interface is a `using` alias of its `std::function`, its
parameters named, `using Tick = std::function<void(int32_t i)>;`, so C++
code passes any lambda that fits; core's role names are the
`std::function` itself. A nullable is the runtime's `NullableParam<T>`
(a class's `shared_ptr` as it is), which `nullptr` makes null; a
nullable function also takes an empty `std::function` as null.

Generated code compiles without warnings under `-Wall -Wextra
-Wpedantic -Werror`, and is tested under AddressSanitizer, UBSan, and
TSan. C++ leaves the order of evaluation of arguments open, so the
backend keeps Temper's left-to-right order wherever it would show.
C++20 code can `co_await` a Temper promise.

Generated headers and `.cpp` files include only the runtime and standard
headers they use (`temper-core/str.hpp`, `<vector>`, …); include
`temper-core/core.hpp` for all of it. The runtime and the standard
headers it uses are still most of what a file including a library's
header parses, so where many files include one, a precompiled header
pays that once per target, not once per file (about 3x faster per
file in our measurements, with g++ 13 at `-O0`):

```cmake
target_precompile_headers(myapp PRIVATE <ordable/init.hpp>)
# or, for every Temper library at once:
target_precompile_headers(myapp PRIVATE <temper-core/core.hpp>)
```

Keep it `PRIVATE`: GCC takes one precompiled header per file. With
ccache, set `sloppiness = pch_defines,time_macros`, or files built
with a precompiled header never hit. Generated CMake projects don't
precompile: their targets compile one to five files, mostly code
rather than headers, so building the header costs more than it saves.

`temper test -b cpp` and `temper run -b cpp` build through ccache
where it's installed, unless `TEMPER_NO_CCACHE` is set or
`CMAKE_CXX_COMPILER_LAUNCHER` names another launcher.
`TEMPER_CXX_JOBS` sets how many files compile at once (one per CPU,
four at most, by default).

> **Note:** Temper's older docs list C++ as "coming soon", and leave it
> out of this list; the C++ backend passes every functional test
> ([inconsistencies](../inconsistencies.md#i3-c-support)).

## C# (`csharp`)

Translates Temper to C#. Targets [.NET][CsDotNet] 6.0; [.NET
Framework][CsDotNetFramework] 4.8 might be supported in the future.

### Translation notes

[Temper function types][CsFn], `@fun` interfaces, translate to
[`Func` delegates][CsFunc], or [`Action` delegates][CsAction] for a
`Void` result, as .NET's design guidelines advise, so two interfaces of
one shape are one C# type and host code passes a lambda or method group.
Core's `Comparator<T>` is `Comparison<T>`, which .NET's sorts take; its
other role names, `Predicate<T>` included, are `Func` or `Action`. The
interface's name and its parameters' names live on in an XML doc
comment on what takes one, its signature as C# writes a delegate's:
`/// <param name="f"><c>int IntOp(int x)</c></param>`, `void` for an
`Action`, and a generic one with the type arguments that use binds,
`<c>bool Predicate&lt;int&gt;(int item)</c>`. Inside the generated code, each file names a
non-generic one by a `using` alias after its namespace, `using IntOp =
Func<int, int>;`, unless another name clashes with it; aliases are only the
file's, so callers see `Func<int, int>`, and a generic one stays its
delegate, as C#'s aliases take no type parameters. `Func` and
`Action` take at most 16 parameters, so an interface with more is a
`delegate` of its own name, `public delegate int Wide(int a1, …, int
a17);`.

[Temper nullable types][CsOrNull], such as `A?`, translate to nullable
value types or nullable reference types. Nullable reference types need
newer versions of C#, so .NET Framework 4.8 support would need to
represent these as ordinary reference types.

C# has no nullable form that fits every type parameter (`T?` of an
unconstrained `T` is a plain `int` for `T = int`), so the runtime's
`TemperLang.Core.Optional<T>` stands in for one in two places: a
top-level `T?` of a type parameter that isn't bounded by a class or
interface, and any `X?` inside a type argument, generic or not. So
`List<Int?>` is `IReadOnlyList<Optional<int>>` and `Promise<String?>`
is `Task<Optional<string>>`, while a parameter's or result's own `Int?`
stays `int?`. A function type's own parameters and results count as
top-level where the function type is (also inside another function
type's): `Mapper<String, Int?>` is `Func<string, int?>`. In a type
argument, an `X?` that a `@fun` interface writes in its own declaration
is still C#'s own, as `@fun` interfaces are nominal and generic code
only ever sees one whole: with `@fun interface IntMaybe(i: Int): Int?`,
`List<IntMaybe>` is `IReadOnlyList<Func<int, int?>>` and
`List<IntMaybe?>` is `IReadOnlyList<Optional<Func<int, int?>>>`. But an
`X?` from the interface's type parameters is `Optional<X>` there, as
generic code's `Mapper<T, T?>` has it, so `List<Mapper<String, Int?>>`
is `IReadOnlyList<Func<string, Optional<int>>>`, and with `@fun
interface Mixed<T>(x: T?): Int?`, `List<Mixed<String>>` is
`IReadOnlyList<Func<Optional<string>, int?>>`. A declaration's C# types
follow from its own Temper types and the interfaces' declarations
alone, and generic and concrete code agree on everything nested, so
lists and builders pass through unconverted; where generic code's
`Func<T, Optional<T>>` meets a `Func<int, int?>`, the function value is
wrapped (so the wrapper isn't the same object). That goes layer by layer, either way, at any
depth: a function is wrapped, its parameters converting back and its
result forward at each call, and a nullable function is read once and
converted if it's there, by `Optional<T>.Convert`
(`m.Convert<Func<int, int?>>(f => (int a) =>
Optional.ToNullable<int>(f(a))).OrNull()`). A list or other type
argument never converts; its items do, as they're read or given.

For hosts, a plain value converts to an `Optional<T>`, and so does a
null reference, as none (`Optional<string> s = null`);
`Optional.None` is none for any `T`, `Optional.Some(x)` a value, and
`Optional.Of(x)` either, from a `T?`; C# converts nothing from an
interface, so an `IReadOnlyList<int>` takes `Optional.Of`. Read one with `HasValue`,
`Value`, `TryGet`, `Or(fallback)`, or `OrNull()`. `AsOptionals()` and
`AsNullables()` give views, not copies, of a host's lists and
dictionaries' values: a `List<int?>`'s view works as a `ListBuilder`,
its additions reaching the host's list. Beware `default` where C#
types it by `T` first: a lambda returning `i > 0 ? i : default` gives
`Some(0)`, not none, as `int? x = b ? i : default` gives 0 in plain C#.
The names follow [DotNext][CsDotNext]'s `Optional<T>` where they mean
the same, for familiarity, but it isn't a drop-in match. Where they
differ:

- Two states, none or a value, where DotNext has three (undefined,
  null, and a value): Temper's `T?` is flat, so a null is none, and
  `HasValue` is all there is to test. DotNext's `IsNull`,
  `IsUndefined`, and `Optional.Null<T>()` have no counterpart.
- `Optional.None` is typeless, converting to every `Optional<T>`, so
  hosts needn't write `T`; DotNext's `Optional.None<T>()` can't sit
  beside it, as C# allows no property and method of one name.
  `Optional<T>.None` matches DotNext's.
- `Optional.Some(null)` throws, as a null can't be a value; use
  `Optional.Of` for a value that may be null.
- `Optional.Of` makes one from a `T?`, value type or reference, where
  DotNext has `ToOptional` for value types.
- `ToString()` is empty for none, as `Nullable<T>`'s is.
- Equality is `IEquatable<Optional<T>>` only: symmetric, and never
  equal to a plain `T` (DotNext's `Equals(T)`), with no
  `IStructuralEquatable` or operators (`==`, `|`, `^`, `true`).
- The implicit conversion from a `T` stays, as DotNext's does, so
  hosts pass plain values, with the `default` trap above.
- Members DotNext lacks, which generated code uses: `Up` (a subtype's
  optional as its supertype's), `Wrap` (function values between
  generic and concrete types), `ToNullable`, `ToObject` (null for
  none), and the `AsOptionals` and `AsNullables` views.
- Members of DotNext's it lacks, such as `OrThrow`, `OrInvoke`,
  `OrDefault`, `ValueOrDefault`, `If`, `Flatten`, `Box`, and the
  async helpers; `Convert` takes a plain converter, with a null result
  as none.

Temper doesn't depend on DotNext, as its 2.x and later releases need
.NET Standard 2.1, which .NET Framework 4.8 lacks, and its current
ones .NET 10.

To show intent clearly, Temper collection types translate to .NET
generic interfaces, including "ReadOnly" variants as appropriate. For
example, Temper [`Listed<T>`][CsListed] and `List<T>` both translate to
[`IReadOnlyList<T>`][CsIReadOnlyList], whereas `ListBuilder<T>`
translates to [`IList<T>`][CsIList]. Similar rules apply to Temper's
`Mapped` types and .NET [`Dictionary`][CsDictionary] types, except that
maps created in Temper always keep insertion order. .NET's `IList`
doesn't subtype `IReadOnlyList`, even though its [`List`][CsNetList]
implements both, and likewise for `Dictionary`, so Temper generates
overloads of functions taking a `Listed` that accept any of `List`,
`IList`, or `IReadOnlyList`, and likewise for `Mapped`.

Each Temper library is translated to a .NET [project][CsNetProject]
and [assembly][CsAssembly], and each module to a
[.NET namespace][CsNamespace], with a subdirectory for each
subnamespace. Each type defined in Temper gets its own C# file, and a
module's top level goes in a static `…Global` class. Parameter names
are part of a C# API, so they're never renamed.

Temper's [logging `console`][CsConsole] translates to the
[`Microsoft.Extensions.Logging` framework][CsMsLogging] on modern .NET.
That framework usually [creates loggers by dependency
injection][CsMsLoggingDi], which doesn't suit static classes and static
initialization, so Temper generates static methods to give a library
its `ILogger`. Without one, generated libraries log through
[`System.Diagnostics.Trace`][CsTrace].

### Tooling notes

Each Temper library gets a [`.csproj` file][CsCsProj], so each builds
to its own .NET assembly.

The only .NET setting in [`config.temper.md`][CsConfig] today is
`CSharpConfig`'s `rootNamespace` ([Configuration](#configuration)). It
sets the project's root namespace, the assembly's name, and the
presumed NuGet [package ID][CsPackageId].
Microsoft has advice on [choosing a namespace][CsNamespaceSelection].

Temper [`test` blocks][CsTestBlocks] translate to the
[MSTest framework][CsMsTest]: a test class per module, and a test
method per test. Temper provides soft assertions within tests.

[CsAction]: https://learn.microsoft.com/en-us/dotnet/api/system.action-1
[CsAssembly]: https://learn.microsoft.com/en-us/dotnet/standard/assembly/
[CsConfig]: ../guide/tutorial/04-modules-and-libraries.md#library-configuration
[CsConsole]: ../language/builtins.md#console
[CsCsProj]: https://learn.microsoft.com/en-us/aspnet/web-forms/overview/deployment/web-deployment-in-the-enterprise/understanding-the-project-file
[CsDictionary]: https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.dictionary-2
[CsDotNet]: https://dotnet.microsoft.com/en-us/platform/support/policy/dotnet-core
[CsDotNetFramework]: https://dotnet.microsoft.com/en-us/download/dotnet-framework
[CsDotNext]: https://www.nuget.org/packages/DotNext
[CsFn]: ../language/types.md#function-types
[CsFunc]: https://learn.microsoft.com/en-us/dotnet/api/system.func-2
[CsIList]: https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.ilist-1
[CsIReadOnlyList]: https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.ireadonlylist-1
[CsListed]: ../language/types.md#interface-listed
[CsMsLogging]: https://learn.microsoft.com/en-us/dotnet/api/microsoft.extensions.logging
[CsMsLoggingDi]: https://learn.microsoft.com/en-us/aspnet/core/fundamentals/logging/#create-logs
[CsMsTest]: https://learn.microsoft.com/en-us/dotnet/core/testing/unit-testing-with-mstest
[CsNamespace]: https://learn.microsoft.com/en-us/dotnet/csharp/fundamentals/types/namespaces
[CsNamespaceSelection]: https://learn.microsoft.com/en-us/dotnet/standard/design-guidelines/names-of-namespaces
[CsNetList]: https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.list-1
[CsNetProject]: https://learn.microsoft.com/en-us/dotnet/core/tutorials/library-with-visual-studio-code
[CsOrNull]: ../language/types.md#type-relationships
[CsPackageId]: https://learn.microsoft.com/en-us/nuget/nuget-org/id-prefix-reservation
[CsTestBlocks]: ../guide/tutorial/04-modules-and-libraries.md#unit-tests
[CsTrace]: https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.trace

## Java (`java`)

Translates Temper to Java 17 source, and a Maven project
([Java 17]). A module's top level goes in a `…Global` class, with a
`…Main` class to run it, and each type gets its own file. Classes also
get a `Builder`, since Java has no named arguments. A class's public
static properties are read through static getters
(`Policy.getStandard()`, `isX()` for a `Boolean`), never fields, so host
code can't reassign them.

[Temper function types][JavaFn], `@fun` interfaces, translate to
`@FunctionalInterface` interfaces of their own names, whose one method,
`apply`, keeps their parameters' names: `@fun export interface Tick(i:
Int): Void;` is `public interface Tick { void apply(int i); }`, so host
code passes a lambda or a method reference. Core's role names are the
JDK's interfaces of the same meaning: `Mapper<T, R>` is `Function<T,
R>`, `Predicate<T>` `Predicate<T>`, `Comparator<T>`
`java.util.Comparator<T>`, `Consumer<T>` `Consumer<T>`, `Supplier<T>`
`Supplier<T>`, `Accumulator<A, T>` `BiFunction<A, T, A>`,
`EntryMapper<K, V, R>` `BiFunction<K, V, R>`, and `EntryConsumer<K, V>`
`BiConsumer<K, V>`. Of primitive type arguments (`Int`, `Int64`,
`Float64`, and a `Supplier`'s `Boolean`), they're the JDK's primitive
interfaces, as its own APIs use: `Mapper<Float64, Float64>` is
`DoubleUnaryOperator`, `Mapper<T, Int>` `ToIntFunction<T>`,
`Predicate<Int>` `IntPredicate`, `Supplier<Boolean>` `BooleanSupplier`,
`Accumulator<Int, Int>` `IntBinaryOperator`, `EntryConsumer<K, Int>`
`ObjIntConsumer<K>`; `Comparator` has none. Only a value typed so
directly (a parameter, result, local, or field) has a primitive
interface; inside another type's type arguments (`List<Mapper<Int,
Int>>` is `List<Function<Integer, Integer>>`, also in a map, a
`Promise`, a generic class, or a role's own parameter or result), and
nullable (`Mapper<Int, Int>?` is `@Nullable Function<Integer,
Integer>`, as an `Int?` is an `Integer`), a role is always its generic
interface, so no list or map is ever copied to convert it. Converting
between names, `Step(f)`, is a method reference, `f::apply`, as is a
value going between the two forms: an item read from such a list, given
where an `IntUnaryOperator` is wanted (`Core.listGet(ops, 0)::apply`), or
put into one (`plus::applyAsInt`), and a generic function's result,
`Mapper<T, T>`, at `Int` (`Global.<Integer>sameOf()::apply`). Calling
one calls its own method, `Core.listGet(ops, 0).apply(1)`.

Java allows no other bound beside a type variable, so a type parameter
bounded by another and by more types, `<W extends Titled, V extends
Sized & W>`, declares only the type variable, `<V extends W>`, and casts
its values where they're used as the others. Those bounds vanish from
Java signatures, so host code can pass a value that doesn't meet them,
and a `ClassCastException` comes where it's used as one.

Still to write up: how nullable types translate, primitive and boxed types,
overloads for optional arguments, picking a Java package and Maven
identifiers (`JavaConfig`, [Configuration](#configuration)), and the
generated POM.

[Java 17]: https://docs.oracle.com/javase/specs/jls/se17/html/index.html
[JavaFn]: ../language/types.md#function-types

## JavaScript (`js`)

Translates Temper to JavaScript ES modules, with types in JSDoc comments
for [TypeScript][TS-compat], checked with `tsc --strict`.

### Translation notes

Temper `interface` types translate to names that work with JavaScript's
`instanceof` operator. Your JavaScript code may use
[*InterfaceType.implementedBy*][temperlang-core-code] to make classes
that implement Temper interfaces.

`temper.out/js` has a [source map] for each generated file, so a
JavaScript debugger shows the Temper code it came from.

A `@fun` interface is a JSDoc `@callback` with its parameters' names,
which the module's public file declares again as a `@typedef`, so
TypeScript users name it (`import("lib/mod").Tick` from another
library) and pass any function that fits. Core's role names are written as function types.

### Tooling notes

Tests translate to [Mocha] tests, and a [`package.json`][package.json]
makes `npm test` run them.

> **Note:** Temper's older docs say the JavaScript backend targets
> ES2018, and its getting started guide says Node 14 or later, while a
> 0.x release note requires Node 18
> ([inconsistencies](../inconsistencies.md#i5-node-and-javascript-versions)).

[TS-compat]: https://www.typescriptlang.org/docs/handbook/jsdoc-supported-types.html#types-1
[temperlang-core-code]: https://www.npmjs.com/package/@temperlang/core?activeTab=code
[source map]: https://web.dev/source-maps/
[Mocha]: https://mochajs.org/
[package.json]: https://docs.npmjs.com/cli/v9/configuring-npm/package-json

## Lua (`lua`)

Translates Temper to Lua: an `init.lua` per library, a rockspec, and
LuaCATS type annotations, checked with LuaLS. Generated code runs on
Lua 5.1 and later, and on LuaJIT; it's tested on Lua 5.1, 5.4, and
LuaJIT 2.1.

A `@fun` interface is a LuaCATS `@alias` of its function type, generic
too (`---@alias lib.Mapping<A, B> fun(a: A): B`), which annotations in
other modules and libraries name by its qualified name, so Lua code
passes any function that fits; core's role names are written as
function types. Having no value, it's in no module's table, its tests'
included.

> **Note:** a few features need Lua 5.3 or later: std `regex` (Lua's
> `utf8`), and on 5.1 and LuaJIT, `String.toInt32()` takes `"2.0"`, and
> `Float64.max` and `min` miss a NaN first argument
> ([inconsistencies](../inconsistencies.md#i13-lua-versions)). On 5.1
> and LuaJIT, std `net`'s LuaSocket client sends one request at a time,
> each blocking until it's done, as LuaSocket can't yield there.

## Python (`py`)

Translates Temper to Python 3 with type annotations, checked with mypy
and pyright in strict mode. Targets [Python 3.11][python-3.11.0] and
later; for best support, use CPython.

### Translation notes

Temper's [*Void*](../language/types.md#class-void) type translates to
returning Python's `None`.

A `@fun` interface is a `TypeAlias` of its `Callable`, `Tick:
TypeAlias = Callable[[int], None]`, so Python code passes any function
that fits. Core's role names, and a generic interface whose signature
leaves out a type parameter or names them out of order (a generic alias
takes its type arguments in the order its signature names them), are
the `Callable` itself. Since a `Callable` has no parameter names, the
alias's docstring lists them.

Temper default expressions are evaluated as needed, so they don't
suffer the [singly evaluated default expression pitfall][default-pitfall].

Names translate to Python's conventions: `snake_case` for functions,
methods, and properties, and a leading `_` for what isn't exported.
A name that's a Python keyword gets a trailing `_` (`from_`). A
parameter or local keeps its name even when a builtin has it, so a
constructor's parameters, which Python code may pass by name, are
`Option(help=…, type=…)`. Where a function's own names hide a builtin
its code needs, it reaches the builtin through the `builtins` module
(`_builtins.len(items)`). A module-level name that a builtin has gets
a trailing `_` (`max_`), as does a member named for a builtin that a
class body uses (`int_`, `property_`); other members keep theirs
(`map`).

On Windows, before Python 3.15, logging characters outside the
system's code page (as `✅`) to a pipe or file needs Python's UTF-8
mode (`PYTHONUTF8=1`), which `temper run` and `temper test` set.

[python-3.11.0]: https://docs.python.org/release/3.11.0/
[default-pitfall]: https://towardsdatascience.com/python-pitfall-mutable-default-arguments-9385e8265422

## Rust (`rust`)

Translates Temper to a Rust crate (edition 2021, `rust-version`
1.71.1). Classes are reference-counted handles (`Arc`), strings are
`Arc<String>`, failure is a `Result`, and module state is safe across
threads. Generated code passes clippy.

A `@fun` interface is a `type` alias of its function type, `pub type
Tick = Arc<dyn Fn(i32) + Send + Sync>;`, so Rust code passes any
closure in an `Arc`; its doc comment names its parameters. One with a
type parameter its signature doesn't name, which a Rust alias can't
have, and core's role names are the function type itself.

A generic class's statics are in an `impl` of their own, its type
parameters given types that meet their bounds, `impl Box<()>`, so host
code calls `Box::wrap(14)` with no type arguments, which Rust couldn't
infer (E0283); `Box::<i32>::wrap(14)` doesn't compile.

