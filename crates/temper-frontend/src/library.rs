//! One arena per library build: every file's tree, appended into one
//! [`Tree`] with one set of [`Names`] and literal values, and the
//! diagnostics so far.
//!
//! Positions are library-wide: each file's byte offsets are shifted by the
//! file's base, so a [`Span`] alone says which file it's in
//! ([`Library::locate`]). Each node keeps an origin link to the parse node
//! it came from, also shifted, so the files' parse results stay usable for
//! formatting and the language server.

use crate::builtins::ERROR_ROOT;
use crate::corelib;
use crate::stdlib;
use temper_syntax::ast::{self, Value};
use temper_syntax::lex::SourceKind;
use temper_syntax::module::{Genre, build_module};
use temper_syntax::names::{NameId, Names};
use temper_syntax::parse::{Parsed, parse};
use temper_syntax::tree::{NodeId, NodeKind, Span, Tree};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModuleId(pub u32);

/// A module: the files in one directory, which `import` names by its path.
#[derive(Debug)]
pub struct Module {
    /// Its directory, as `/a/b`, without a trailing `/`; `.` for the
    /// current directory.
    pub dir: String,
    pub files: Vec<FileId>,
}

/// A source file in the library.
#[derive(Debug)]
pub struct File {
    pub path: String,
    pub module: ModuleId,
    pub parsed: Parsed,
    /// Where its offsets start in library-wide positions.
    pub base: u32,
    /// Where its parse nodes start in library-wide origins.
    pub origin_base: u32,
    /// Its module code, a block.
    pub root: NodeId,
    /// Whether it's core's own ([`Library::in_core`]), decided once, as
    /// it's added.
    pub core: bool,
}

/// A diagnostic's level. An error fails the build; a warning is for
/// what genuinely isn't a mistake; a hint (Kotlin's info) is advice
/// about correct code, for editors: the LSP and the playground show it,
/// the CLI only with `-v`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Hint,
    Warn,
    Error,
}

/// A problem found while building, at a library-wide span.
#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub level: Level,
    pub message: Message,
    pub span: Span,
}

/// A place that may fail, as a message names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailingPlace {
    /// A call, `new` and `a[i]` included.
    Call,
    Await,
    Throw,
}

impl FailingPlace {
    /// "This call may fail with `t`", or for a `throw`, "This throw fails
    /// with `t`".
    fn fails_with(self, t: &str) -> String {
        match self {
            FailingPlace::Call => format!("This call may fail with {t}"),
            FailingPlace::Await => format!("This await may fail with {t}"),
            FailingPlace::Throw => format!("This throw fails with {t}"),
        }
    }
}

/// A member Temper calls with no call written, which can't declare
/// `throws` (`no-hidden-failures`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HiddenCall {
    /// A getter, by its property's name.
    Getter(String),
    /// A setter, by its property's name and its parameter's.
    Setter(String, String),
    /// `toString()`, which string interpolation calls.
    ToString,
}

impl HiddenCall {
    /// The member a message names: "this getter", "this setter", or
    /// "toString()".
    fn member(&self) -> &'static str {
        match self {
            HiddenCall::Getter(_) => "this getter",
            HiddenCall::Setter(..) => "this setter",
            HiddenCall::ToString => "toString()",
        }
    }

    /// The method it could be instead: "a method, as getLevel()".
    fn method(&self) -> String {
        match self {
            HiddenCall::Getter(name) => format!("a method, as get{}()", capitalized(name)),
            HiddenCall::Setter(name, param) => {
                format!("a method, as set{}({param})", capitalized(name))
            }
            HiddenCall::ToString => "a method of another name".to_string(),
        }
    }
}

/// What a place that may fail where nothing may is part of, as a message
/// names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FailingOwner {
    /// A function that can't fail.
    Function,
    /// A class's own constructor that can't fail, which runs its
    /// instance fields' initializers and its parameters' defaults too.
    Constructor,
    /// The constructor a class without one of its own implies, in its
    /// fields' initializers or its parameters' defaults.
    ImpliedConstructor,
    /// The body of a member Temper calls with no call written, which
    /// can't declare `throws` (`no-hidden-failures`).
    Hidden(HiddenCall),
}

/// What a diagnostic says, named as Kotlin Temper's message templates
/// where there's one.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// From the grammar step.
    Syntax(ast::Message),
    UndeclaredName(String),
    /// A builtin used in a way it doesn't support, by its name.
    MalformedSpecial(String),
    MalformedDeclaration,
    MalformedFunction,
    /// Assigning to something that isn't a name, member or element.
    MalformedAssignment,
    /// Assigning to something that isn't a `var`.
    IllegalAssignment(String),
    /// `break` or `continue` with no loop or label to go to.
    NoJumpTarget(&'static str),
    ReturnOutsideFunction,
    /// `yield` or `await` outside any function.
    YieldingOutsideGeneratorFn(&'static str),
    /// `for (x of xs)` without `let`.
    ExpectedDeclarationForOf,
    /// `for (let x = 1 of xs)`.
    OfDeclarationInitializer,
    /// A name declared after a statement's macro name resolved past it.
    DeclaredAfterUse(String),
    /// In a `when` block, something that's not a case.
    InvalidBlockContent,
    /// A `when` case without `->` and a value.
    MissingCaseValue,
    /// A `when` case after `else`.
    ElseMustBeLast,
    /// A `when` case's test that isn't one, as a `case` without a pattern.
    InvalidCaseCondition,
    /// A second `as` for a destructured name.
    MultipleRenames,
    /// `...` in a destructuring declaration that isn't an import.
    WildcardWithoutImport,
    /// `import` of a module that isn't there, or isn't supported yet.
    ImportFailed(String),
    /// `import` of a module through a symbolic link, which the compiler
    /// doesn't follow.
    ImportThroughLink(String),
    /// Importing a name the module doesn't export: the module, the name,
    /// and an export of a similar name, if there's one.
    NotExported(String, String, Option<String>),
    /// Ours: a module namespace, `rx` after `let rx = import("std/regex")`,
    /// used other than as `rx.member`, by its name.
    NamespaceNotValue(String),
    /// Ours: `new a.C()` where `a` isn't a module namespace, by `a`'s text.
    NewQualifierNotNamespace(String),
    /// An object literal whose property names no visible constructor takes.
    NoSignatureMatches,
    /// An object literal's property that its class's constructor doesn't
    /// take: the class, the property, and what was likely meant, or what
    /// it has.
    NoLiteralProperty(String, String, String),
    /// An object literal that several classes' constructors match: their names.
    MultipleConstructorsMatch(String),
    /// A constructor parameter without a default that an object literal skips.
    NoValuePassed(String),
    /// An object literal whose names fit another class's constructor than
    /// the type wanted there takes: the type wanted and that class.
    ObjectLiteralWantsOther(String, String),
    /// `class C extends D` where `D` is a class: their names.
    CannotExtendConcrete(String),
    /// `class C extends S` where `S` is a sealed interface declared in
    /// another module, as core's `Listed`: their names. Kotlin's
    /// `CannotExtendSealed`, which names where `S` is declared where
    /// this names `S`.
    CannotExtendSealed(String, String),
    /// `interface I(x: Int)`.
    ConstructorArgumentInInterfaceType,
    /// Ours: `interface I { x: Int = 1 }`; interfaces may define only
    /// abstract properties.
    InterfaceBackedProperty(String),
    /// A type parameter of an interface's method, which may be
    /// overridden, by its name.
    TypeParameterInInterfaceMethod(String),
    /// A class's members without `public`, `protected` or `private`: the
    /// class, and the members as Kotlin lists them, `[.x, get.y(...)]`.
    MissingMemberVisibility(String, String),
    /// A concrete class lacking an abstract member it inherits: the class,
    /// the member, the type declaring it, and a declaration to add.
    MissingMethodDefinition(String, String, String, String),
    /// A class below more than one `@auto("==")` interface, listed.
    MultipleAutoOptions(String),
    /// An override narrower than what it overrides: the class, the member,
    /// its visibility, and the type declaring the overridden one.
    IncompatibleVisibility(String, String, String, String),
    /// A property, or a getter overriding one, narrower than what it
    /// overrides: the type declaring that.
    OverrideLowersVisibility(String),
    /// A type parameter of a sealed interface's direct subtype that isn't
    /// one of the type arguments it gives the interface: the subtype.
    SealedSubtypeTypeParam(String),
    /// `static get p` or `static set p`: `get` or `set`, and the name.
    StaticAccessor(String, String),
    /// A static member and an instance member of one name: the class or
    /// interface declaring the static and its kind, the one declaring the
    /// instance member, which it may inherit, and its kind (`property`,
    /// `method`, `getter`, or `setter`), and the name (t922).
    StaticAndInstanceMember(String, &'static str, String, &'static str, String),
    /// A class's constructor after its first, as a class has one.
    SeveralConstructors,
    /// A header parameter, `class C(x: Int)`, beside an explicit
    /// constructor: the parameter.
    InputWithConstructor(String),
    /// `@connected(x)` with `x` not a list of backend names: its text.
    ConnectedBackendsNotNames(String),
    /// A function that lists backends in `@connected([…])` without a
    /// Temper body for the others.
    ConnectedBackendsNeedBody,
    /// An override whose signature differs from what it overrides: the
    /// class, the member as [`Message::IncompatibleVisibility`] names it,
    /// its signature, the one it should have, and the supertype.
    IncompatibleSignature(String, String, String, String, String),
    /// `this` outside a class or interface.
    ThisOutsideClassBody,
    /// `new I()` for an interface `I`.
    CannotInstantiateAbstractType(String),
    /// Ours: `new T()` for a type parameter `T`, which may stand for an
    /// interface or a class without a fitting constructor: its name.
    CannotInstantiateTypeParam(String),
    /// Ours: `extends T` for a type parameter `T`, which isn't known to
    /// be an unsealed interface: its name.
    CannotExtendTypeParam(String),
    /// Ours: core's bodiless `@connected` declaration of a name that no
    /// builtin has, as a misspelled `export let pancik;`: its name.
    ConnectedNotBuiltin(String),
    /// `new T()` for a builtin class `T` that core gives no public
    /// constructor, as `Int32` or `Empty`. Kotlin's `NotConstructible`,
    /// which its interpreter reports.
    NotConstructible(String),
    /// A use of `this` in a constructor, or a field's initializer, before
    /// every field is set (notes/typing.md, "Fields first"): what's done,
    /// as "Calling this.f()", and the fields not yet set.
    ThisBeforeFieldsSet(String, Vec<String>),
    /// A field that some path through the constructor doesn't set, or,
    /// with no constructor, that has no initializer, as Kotlin reports
    /// the latter.
    PropertyNotInitializedInConstructor(String),
    /// A local read where some path to it doesn't assign it, as Kotlin
    /// Temper's `UseBeforeInitialization`, without its paths.
    UseBeforeInitialization(String),
    /// An exported declaration whose public signature names a type of its
    /// module that isn't exported, as Kotlin Temper's
    /// `ExportNeedsNonExported`.
    ExportNeedsNonExported(String),
    /// Assigning a member that isn't a `var`: the member, its class.
    IncompatibleUsage(String, String),
    /// A value of the wrong type stored: the target's type, the value's.
    /// Kotlin's `IllegalAssignment`.
    CannotAssign(String, String),
    /// A value of the wrong type passed: the expected type, the value's.
    ExpectedSubType(String, String),
    /// Ours: null where a non-null type is wanted, or a name whose value
    /// is null there, as Kotlin Temper works it out ("Expected subtype of
    /// Int32, but got Int32?" in Kotlin): the name, if it's one, and the
    /// type wanted.
    NullHere(Option<String>, String),
    /// A condition that isn't a `Boolean`: the expected type, the value's.
    ExpectedValueOfType(String, String),
    /// A `Void` value stored or passed. Kotlin's `ExpectedNonVoid`.
    VoidAsValue,
    /// Ours: `Void` named where a value's type goes, as `x: Void` or
    /// `List<Void>`, rather than as what a function returns.
    VoidTypeNotValue,
    /// `Never` without the type it stands for, which Kotlin Temper
    /// rejects only where it's used, with odd messages ("Cannot translate
    /// Never").
    BareNever,
    /// Ours: Temper 0.6.0's variance marker on a type parameter, `@out` or
    /// `@in`: which one. Type parameters are invariant now.
    VarianceGone(String),
    /// A call with too few or too many arguments: how many parameters.
    ArityMismatch(usize),
    /// A generic type or call with too few or too many type arguments, or
    /// a generic type named without them: the type's or function's name,
    /// its type parameters' names, and, where the checked type of `is` or
    /// `as` says, what they are, as `Pair<Int32, String>`. Kotlin Temper
    /// reports nothing.
    TypeArityMismatch(String, Vec<String>, Option<String>),
    /// `object.key` where `object`'s type has no member `key`: the key
    /// and the type. Kotlin's `BecauseNoSuchMember`.
    NoMember(String, String),
    /// A walk, as `forEach`, of a `MapBuilder` or a `Mapped`: a member and
    /// the type shown.
    MapWalkOfBuilder(String, String),
    /// A private member used outside its class: the member and the class.
    /// Kotlin's `MemberNotPubliclyAccessible`.
    NotPubliclyAccessible(String, String),
    /// A static member named bare, not as `C.name`. Kotlin's
    /// `StaticMemberNeedsQualified`.
    StaticNeedsTypeName,
    /// An assignment to a static member, even a `var`, which tmpl has no
    /// form for: the member and its class. Kotlin's
    /// `CannotAssignStaticMember`.
    CannotAssignStatic(String, String),
    /// A function without a return type where nothing gives it one.
    MissingReturnType,
    /// A declaration without a type whose only values are null, as `let
    /// a = null;`: null has no type of its own (notes/typing.md, "Null").
    /// The declaration's name.
    NullNeedsType(String),
    /// Arguments that don't fit the variant of a builtin that a call
    /// picks: the variant, the types it wants, and the arguments'. Kotlin's
    /// `SignatureInputMismatch`.
    SignatureMismatch(String, String, String),
    /// Ours: an operator no variant of which takes its operands' types,
    /// none of them a class's, as `x * 2` for `x: AnyValue`, `1 + f` for
    /// a function `f`, or `s++` for a `String`: the operator as written,
    /// and the types. Kotlin Temper reports "Actual arguments do not
    /// match signature" against `Int32`'s variant.
    NoOperatorFor(String, Vec<String>),
    /// Ours: an expression whose type typing couldn't work out, or a call
    /// it couldn't resolve, in a library with no other error, where
    /// translation would fail without saying why: what it is, as "this
    /// `*`" or "the call of `f`", and whether only what it calls is
    /// unknown, not its type.
    NotWorkedOut(String, bool),
    /// An operator with no meaning for its first operand's class or
    /// interface, which has no method marked `@operator` for it: the
    /// type, the operator as written, and the one to mark, `==` or
    /// `<=>`. Kotlin Temper reports "Actual arguments do not match
    /// signature" against `Int32`'s variant; this is the wording of
    /// temperlang/temper#515.
    NoSuchOperator(String, String, &'static str),
    /// `===` or `!==`, reference identity, which no type supports yet: the
    /// first operand's type, if typing knows it, the operator as written,
    /// and the value comparison to use instead, `==` or `!=`.
    NoReferenceIdentity(Option<String>, &'static str, &'static str),
    /// A method a class inherits from more than one supertype, none
    /// overriding the others: the inputs, `this` first, and each one's
    /// signature. Kotlin's `NoCalleeMatching`.
    NoCalleeMatches(String, String),
    /// A generic call's type parameter, written with its bound, solved to
    /// a type that doesn't fit the bound.
    TypeFormalBound(String, String, String),
    /// What may fail, in a function literal whose place is a generic
    /// call's error parameter, named, that its body can't give, as its
    /// parameters' types need it too.
    ErrorNotInferred(String),
    /// What may fail, in a function literal whose place is a generic
    /// call's error parameter that the call's type arguments give as a
    /// `Never`: the parameter and what's given.
    ErrorGivenNever(String, String),
    /// `throws T` for a `T` that isn't an error type or an error
    /// parameter.
    NotAnErrorType(String),
    /// `throws Error`, the error root, which isn't one a function may
    /// throw.
    ThrowsRoot,
    /// A declared error, of the type named, at a failing place in what
    /// can't fail: a function, a constructor, or a hidden call's body.
    UndeclaredError(FailingPlace, String, FailingOwner),
    /// Core's `Error` itself, an error of no declared type, which no
    /// function but a test may throw, in one that can't fail.
    UnhandledRootError,
    /// Errors of several libraries, their roots named, which no function
    /// may let pass, as it throws one type.
    JoinPassed(String),
    /// What may fail, a call (`true`) or an `await` (`false`), with the
    /// error type named, propagating without `try`.
    TryRequired(bool, String),
    /// An assignment, of its operator, whose target is a `try`, which
    /// binds tighter (`try m[k] -= 1`): the same assignment with `try`
    /// after the `=`, where that marks all it should, then as written in
    /// `try do { … }`.
    TryBeforeAssignment(String, Option<String>, String),
    /// A compound assignment, as `+=` or `++`, of something it can't
    /// change, as `f() += 1`.
    NotAssignable(String),
    /// A compound assignment, as written, whose own read or write of its
    /// target may fail, with the error type named, propagating without
    /// `try`, which can only go around it.
    TryRequiredAssignment(String, String),
    /// A `try` whose operand may fail, with all it marks handled by the
    /// `orelse` (`false`) or `catch` (`true`) around it; then whether
    /// wrapping that handler in the `try` would do, as the `try` is its
    /// operand and no handler is around it.
    UselessTry(bool, bool),
    /// A handler whose body may fail with core's `Error` itself, which it
    /// can't check (`true` for a generator's body, whose `next()` wraps
    /// what it throws).
    RootHandled(bool),
    /// A declared error, of the first type, at a failing place in a
    /// function that throws the second, which it isn't one of.
    ErrorMismatch(FailingPlace, String, String),
    /// An error class or interface, named, with type parameters.
    GenericErrorType(String),
    /// A member Temper calls with no call written, which declares
    /// `throws` (`no-hidden-failures`).
    HiddenFailure(HiddenCall),
    /// A handler whose body may fail with an error parameter, named,
    /// which hosts that erase it can't check: not yet.
    GenericHandler(String),
    /// A generator's body that may fail with an error parameter, named,
    /// which its `next()` can't wrap, as it wraps only known types: not
    /// yet.
    GenericGeneratorError(String),
    /// An interface, named, that extends the error root but isn't
    /// sealed.
    UnsealedErrorInterface(String),
    /// A class or interface, named, that extends two error types, the
    /// two named.
    TwoErrorParents(String, String, String),
    /// An error class, named, that extends the error root itself.
    ErrorClassExtendsRoot(String),
    /// An error type, named, whose own `message` isn't a `String` field
    /// or getter.
    ErrorMessageNotString(String),
    /// An error type, named, that declares `cause`, which the runtime
    /// owns.
    ErrorCauseDeclared(String),
    /// A generic call whose arguments bind a type parameter two ways that
    /// joining would blur, one of a type marked `@mayDowncastTo(false)`:
    /// the type parameter and the two types. Kotlin Temper accepts it.
    JoinedApart(String, String, String),
    /// A generic call with a type parameter nothing binds and that can't
    /// take its bound, which names it: the signature, the arguments'
    /// types, and the type wanted, or "unknown". Kotlin's
    /// `TypeActualsUnavailable`.
    CouldNotInfer(String, String, String),
    /// `x is T` or `x as T` that can never succeed: `x`'s type, not
    /// null, and `T`. Kotlin's `ImpossibleRttiCheck`.
    ImpossibleRttiCheck(String, String),
    /// `x is T` or `x as T` that isn't allowed, and why: `T`, and `x`'s
    /// type.
    IllegalRttiCheck(RttiProblem, String, String),
    /// Information: `x is T` or `x as T` where `x` is a `T` already: `T`,
    /// and `x`'s type. Kotlin's `UnnecessaryRttiCheck`.
    UnnecessaryRttiCheck(String, String),
    /// Ours: a `@fun` interface's value where another `@fun` interface,
    /// or the same one with other type arguments, is wanted, whose
    /// function type it would fit, as named function types are nominal
    /// and invariant: its type, the type wanted, and the call of the
    /// wanted interface's name that converts it, as `Check(p)`.
    FunNotOther(String, String, String),
    /// Ours: `new` of a `@fun` interface, which converts nothing: Kotlin's
    /// "Cannot instantiate abstract type", with the call of its name that
    /// converts the arguments instead, as `Check(p)`.
    FunNew(String, String),
    /// Ours: a class or interface that extends a `@fun` interface, which
    /// hosts' function types can't express: `Class` or `Interface`, its
    /// name, and the `@fun` interface's.
    FunSupertype(&'static str, String, String),
    /// Ours: a function literal, or a reference to a declared function or
    /// method, that initializes a `let` without a declared type, so
    /// nothing gives it its interface: the `let`'s name, and `literal` or
    /// `reference`.
    UntypedFunLiteral(String, &'static str),
    /// Ours: a function literal or reference where no `@fun` interface is
    /// wanted (F5 `target-typed-values`): "A function literal" or the
    /// reference as written, and the type wanted instead, if one is.
    FunUnwanted(String, Option<String>),
    /// Ours: a generic function literal, `fn<T>(…) { … }`, anywhere but
    /// as an untyped `let`'s value, where it declares a generic function
    /// (F6 `literals-in-lets`): no function value is generic.
    FunGenericLiteral,
    /// Ours: a reference to a generic function as a value whose type
    /// parameter the `@fun` interface wanted doesn't solve (F5
    /// `target-typed-values`): the interface, the reference as written,
    /// and the type parameter.
    FunRefUnsolved(String, String, String),
    /// Ours: a bare function type, as `fn (Int): Boolean`, which isn't a
    /// type, as function types are named (`@fun` interfaces): the type as
    /// written.
    BareFnType(String),
    /// Ours: a `@fun` interface that breaks Kotlin Temper's documented
    /// rules for one: the interface, and how.
    FunInterfaceRule(String, FunRule),
    /// Ours: a member of a `@fun` interface's value other than `apply`,
    /// which hosts' functions don't share (F2 `only-apply`): the type
    /// and the member.
    FunMember(String, String),
    /// Ours: `p.apply` not called, which is `p` itself (F2
    /// `only-apply`): `p` as written.
    FunApplyUncalled(String),
    /// Ours: an operator on a `@fun` interface's value, which hosts'
    /// functions don't share (F2 `only-apply`): the type and the
    /// operator.
    FunOperator(String, String),
    /// A user's `@connected` class's method with a default argument,
    /// which host code can't share: the method's name.
    ConnectedMethodDefaults(String),
    /// A bodiless method of a user's `@connected` class whose other
    /// methods have Temper bodies: the method's name.
    UserConnectedClassPartialBodies(String),
    /// A bodiless method of a user's `@connected` class that lists
    /// backends, which the others can't run: the method's name.
    UserConnectedClassBackendsNeedBodies(String),
    /// Ours: a regex literal that doesn't parse, and why.
    InvalidRegex(String),
    /// A problem generating `@json` members ([`crate::json`]), as Kotlin's
    /// `JsonInteropMessage` words it.
    JsonInterop(String),
    /// A problem a content tag's library reported while working out its
    /// contexts at compile time ([`crate::autoescape`]). Kotlin's
    /// `ContextAutoescCalloutMessage`.
    ContentTag(String),
    /// Ours: a test in a REPL input after the first, which doesn't run.
    TestsInRepl,
    /// Ours: a feature the settle loop doesn't have yet.
    Unsupported(String),
    /// Ours: the item never settled; the chain of what it waited on.
    NeverSettled(String),
    /// Ours: the step budget ran out.
    OutOfSteps(u64),
}

/// Why a run-time type check, `x is T` or `x as T`, isn't allowed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RttiProblem {
    /// Neither type is a subtype of the other. Kotlin's
    /// `IllegalRttiCheckUpDown`.
    Unrelated,
    /// `T` is a type parameter. `IllegalRttiCheckFormals`.
    Formals,
    /// `T` has a type argument `x`'s type doesn't.
    /// `IllegalRttiCheckActuals`.
    Actuals,
    /// `T` is a final builtin type, which core marks
    /// `@mayDowncastTo(false)`. `IllegalRttiCheckMayDowncast`.
    MayDowncast,
    /// Ours: `T` is a `@fun` interface, which Kotlin Temper documents as
    /// not allowed but doesn't report.
    FunInterface,
    /// `T` is a `@connected` type, which only a sealed supertype may check
    /// for, through sealed supertypes. `IllegalRttiCheckConnected`.
    Connected,
}

/// How a `@fun` interface breaks the rules Kotlin Temper documents for
/// one (its `FunDecorator.kt`), which let backends make it either a named
/// interface or a plain function type. A type parameter of its `apply`
/// is Kotlin's error for any interface's method.
#[derive(Clone, Debug, PartialEq)]
pub enum FunRule {
    /// A supertype other than `AnyValue`, as written.
    Supertype(String),
    /// A member other than one method named `apply`, described, as
    /// `property n` or `static k`.
    Member(String),
    /// No `apply` method.
    NoApply,
    /// `@json`, which adds members.
    Json,
    /// `@fun` on a class, not an interface.
    NotInterface,
    /// Ours: an optional parameter of `apply`, which hosts' function
    /// types can't have: its name.
    Optional(String),
    /// Ours: a body on `apply`, which is abstract, as a host's function
    /// type has no default.
    Body,
    /// Ours: `apply`'s signature names the interface itself, which hosts'
    /// type aliases can't: the other `@fun` interface it does so through,
    /// if one.
    Recursive(Option<String>),
}

impl Message {
    /// Whether it's a type-only error: code that's ill-typed but still
    /// runs as written, as a value that doesn't fit its place (a wrong
    /// argument, assignment, return value, or condition) or an override
    /// whose signature or visibility differs, which Kotlin's interpreter
    /// runs on. The interpreter and dynamically typed backends run it;
    /// statically typed backends fail there, as their compilers would
    /// reject it (tmpl's type-only `Error`). Other errors, as an
    /// undeclared name, a missing member, the wrong number of arguments,
    /// or a parse error, leave nothing that can run, so they fail where
    /// they're reached everywhere.
    pub fn type_only(&self) -> bool {
        matches!(
            self,
            Message::CannotAssign(..)
                | Message::BareNever
                | Message::VoidTypeNotValue
                | Message::BareFnType(..)
                | Message::ExportNeedsNonExported(..)
                | Message::ExpectedSubType(..)
                | Message::NullHere(..)
                | Message::ExpectedValueOfType(..)
                | Message::IncompatibleSignature(..)
                | Message::IncompatibleVisibility(..)
                | Message::OverrideLowersVisibility(..)
        )
    }

    pub fn text(&self) -> String {
        match self {
            Message::Syntax(m) => m.text(),
            // Kotlin Temper 0.6 code's `Bubble` and `bubble()`.
            Message::UndeclaredName(n) if n == "Bubble" || n == "bubble" => format!(
                "{n} has not been declared; Bubble is gone: declare an error type and throw it \
                 (sealed interface MyError extends {ERROR_ROOT} {{}}; throws MyError; throw new \
                 MyError()), return null, or panic() for a bug"
            ),
            Message::UndeclaredName(n) => match crate::stdlib::import_hint(n) {
                Some(hint) => format!("{n} has not been declared; {hint}"),
                None => format!("{n} has not been declared"),
            },
            Message::MalformedSpecial(n) => format!("Use of builtin {n} is malformed"),
            Message::MalformedDeclaration => "Declaration is malformed".into(),
            Message::MalformedFunction => "Function is malformed".into(),
            Message::MalformedAssignment => "Malformed assignment".into(),
            Message::IllegalAssignment(n) => format!("Cannot assign to {n}, which is not a var"),
            Message::NoJumpTarget(what) => format!("No enclosing loop or label for {what}"),
            Message::ReturnOutsideFunction => "return outside a function".into(),
            Message::YieldingOutsideGeneratorFn(what) => {
                format!("{what} outside generator function body")
            }
            Message::ExpectedDeclarationForOf => "Declaration required for `of`".into(),
            Message::OfDeclarationInitializer => {
                "Initializer not allowed on `of` declaration".into()
            }
            Message::DeclaredAfterUse(n) => {
                format!("{n} is declared after a use that it would shadow")
            }
            Message::InvalidBlockContent => "Invalid block content".into(),
            Message::MissingCaseValue => "Missing case value".into(),
            Message::ElseMustBeLast => "Other cases are invalid after else".into(),
            Message::InvalidCaseCondition => "Invalid case condition".into(),
            Message::MultipleRenames => "Extra rename not allowed".into(),
            Message::WildcardWithoutImport => "Wildcard destructure allowed only for import".into(),
            Message::ImportFailed(path) => format!("Import of {path} failed"),
            Message::ImportThroughLink(path) => format!(
                "Import of {path} failed: it goes through a symbolic link, which Temper \
                 doesn't follow; put the library in the work root as a directory, such as \
                 a Git submodule"
            ),
            Message::NotExported(module, name, similar) => match similar {
                Some(similar) => {
                    format!("{module} does not export symbol {name}; did you mean {similar}?")
                }
                None => format!("{module} does not export symbol {name}"),
            },
            Message::NamespaceNotValue(name) => {
                format!(
                    "{name} names a module, not a value; use {name}.name for one of its exports"
                )
            }
            Message::NewQualifierNotNamespace(qualifier) => format!(
                "new takes a class, or a module namespace's, as `new ns.C()`; \
                 {qualifier} is not a module namespace"
            ),
            Message::NoSignatureMatches => "No signature matches".into(),
            Message::NoLiteralProperty(class, name, has) => {
                format!("{class} has no property `{name}`; {has}")
            }
            Message::MultipleConstructorsMatch(names) => {
                format!("Multiple types have matching constructors: {names}")
            }
            Message::NoValuePassed(name) => format!("No value passed for {name}"),
            Message::ObjectLiteralWantsOther(wanted, class) => {
                format!("{wanted} is wanted here, but these properties fit {class}'s constructor")
            }
            Message::CannotExtendConcrete(names) => {
                format!("Cannot extend concrete type(s) {names}")
            }
            Message::CannotExtendSealed(sealed, sub) => format!(
                "Cannot extend sealed type {sealed} from {sub}. {sub} is not declared in the \
                 same module."
            ),
            Message::ConstructorArgumentInInterfaceType => {
                "Constructor parameters are not allowed on interface types".into()
            }
            Message::TypeParameterInInterfaceMethod(name) => {
                format!("Illegal type parameter {name}. Overridable methods don't allow generics")
            }
            Message::InterfaceBackedProperty(name) => {
                format!("Interfaces may not define backed properties like {name}")
            }
            Message::MissingMemberVisibility(class, members) => {
                format!("Members of class {class} require explicit visibility: {members}")
            }
            Message::MultipleAutoOptions(types) => {
                format!("Auto method cannot support multiple supertype(s): {types}")
            }
            Message::MissingMethodDefinition(class, member, from, add) => {
                format!("Type {class} must implement {member} from {from}.  Maybe add `{add}`")
            }
            Message::IncompatibleVisibility(class, member, visibility, from) => format!(
                "Type {class} has method {member} but its visibility is {visibility} which is \
                 narrower than the method it overrides in {from}"
            ),
            Message::OverrideLowersVisibility(from) => {
                format!("Override has lower visibility than in {from}")
            }
            Message::SealedSubtypeTypeParam(sub) => {
                format!("Cannot introduce type parameters in sealed subtype {sub}")
            }
            Message::StaticAccessor(kind, name) => {
                format!("`static {kind} {name}` is not supported; use a static method instead")
            }
            Message::StaticAndInstanceMember(class, st, from, inst, name) => {
                let owners = match class == from {
                    true => format!("Static {st} {name} and {inst} {name} of {class}"),
                    false => format!("Static {st} {name} of {class} and {inst} {name} of {from}"),
                };
                format!(
                    "{owners} share a name; a static and an instance member need different names"
                )
            }
            Message::SeveralConstructors => "A class can have only one constructor; \
                for other ways to make instances, use a static method or an object literal"
                .to_string(),
            Message::InputWithConstructor(name) => {
                format!("Constructor input {name} specified but there is already a constructor")
            }
            Message::ConnectedBackendsNotNames(text) => format!(
                "@connected expects a list of backend names, like [\"cpp\", \"rust\"], not {text}"
            ),
            Message::ConnectedBackendsNeedBody => "A @connected function that lists backends \
                                                   needs a Temper body for the backends not listed"
                .into(),
            Message::IncompatibleSignature(class, member, sig, wanted, from) => format!(
                "Type {class} has method {member} with signature {sig}, but it should be \
                 {wanted} to correctly override from {from}"
            ),
            Message::ThisOutsideClassBody => {
                "`this` may only appear inside a type definition".into()
            }
            Message::CannotInstantiateAbstractType(name) => {
                format!("Cannot instantiate abstract type {name}")
            }
            Message::CannotInstantiateTypeParam(name) => {
                format!("Cannot instantiate type parameter {name}")
            }
            Message::CannotExtendTypeParam(name) => format!("Cannot extend type parameter {name}"),
            Message::ConnectedNotBuiltin(name) => {
                format!("Core's @connected {name} has no body, but no builtin is named {name}")
            }
            Message::NotConstructible(name) => {
                format!("{name} is not a concrete type with a public constructor")
            }
            Message::ThisBeforeFieldsSet(what, fields) => {
                let verb = if fields.len() == 1 { "is" } else { "are" };
                let fields = match fields.as_slice() {
                    [a, b] => format!("{a} and {b}"),
                    [init @ .., last] if !init.is_empty() => {
                        format!("{}, and {last}", init.join(", "))
                    }
                    _ => fields.join(""),
                };
                format!("{what} before {fields} {verb} set")
            }
            Message::PropertyNotInitializedInConstructor(name) => {
                format!("Property {name} not initialized in constructor")
            }
            Message::UseBeforeInitialization(name) => {
                format!("{name} is not initialized along branches")
            }
            Message::ExportNeedsNonExported(name) => {
                format!("Export depends publicly on non-exported symbol {name}")
            }
            Message::IncompatibleUsage(member, class) => {
                format!("Member {member} defined in {class} incompatible with usage")
            }
            Message::CannotAssign(to, from) => format!("Cannot assign to {to} from {from}"),
            Message::ExpectedSubType(expected, got) => {
                format!("Expected subtype of {expected}, but got {got}")
            }
            Message::NullHere(name, wanted) => {
                let wanted = with_article(wanted);
                match name {
                    Some(name) => format!("{name} is null here, but {wanted} is wanted"),
                    None => format!("null where {wanted} is wanted"),
                }
            }
            Message::ExpectedValueOfType(expected, got) => {
                format!("Expected value of type {expected} not {got}")
            }
            Message::VoidAsValue => "Void expressions cannot be used as values".into(),
            Message::VoidTypeNotValue => "Void is only what a function returns, \
                 as f(): Void; it is never a value's type"
                .into(),
            Message::BareNever => {
                "Never needs the type it stands for, as Never<Int> or Never<Void>".into()
            }
            Message::VarianceGone(marker) => {
                format!("Type parameter variance is gone; remove @{marker}")
            }
            Message::ArityMismatch(n) => format!("Wrong number of arguments.  Expected {n}"),
            Message::TypeArityMismatch(name, params, here) => {
                let takes = match params.len() {
                    0 => format!("{name} takes no type arguments"),
                    1 => format!("{name} takes 1 type argument, as {name}<{}>", params[0]),
                    n => format!(
                        "{name} takes {n} type arguments, as {name}<{}>",
                        params.join(", ")
                    ),
                };
                match here {
                    Some(here) => format!("{takes}; here, {here}"),
                    None => takes,
                }
            }
            Message::NoMember(key, t) => format!("No member {key} in {t}"),
            Message::MapWalkOfBuilder(key, t) => {
                format!("No member {key} in {t}; walk `toList()` or `toMap()` instead")
            }
            Message::NotPubliclyAccessible(key, class) => {
                format!("Member {key} defined in {class} not publicly accessible")
            }
            Message::StaticNeedsTypeName => "Type name required for accessing static member".into(),
            Message::CannotAssignStatic(member, class) => format!(
                "Cannot assign to static member {member} of {class}; static members are only initialized at their declaration"
            ),
            Message::MissingReturnType => "Explicit return type required".into(),
            Message::NullNeedsType(name) => {
                format!("Declare a nullable type for {name}: null alone has none")
            }
            Message::SignatureMismatch(sig, expected, got) => format!(
                "Actual arguments do not match signature: {sig} expected {expected}, but got {got}"
            ),
            Message::NoOperatorFor(op, types) => {
                format!(
                    "Operator `{op}` cannot be applied to {}",
                    types.join(" and ")
                )
            }
            Message::NotWorkedOut(what, false) => {
                format!("Temper couldn't work out the type of {what}")
            }
            Message::NotWorkedOut(what, true) => {
                format!("Temper couldn't work out what to call for {what}")
            }
            Message::NoSuchOperator(ty, op, method) => format!(
                "{ty} does not support infix `{op}`; give it a method marked `@operator(\"{method}\")`"
            ),
            Message::NoReferenceIdentity(Some(ty), op, instead) => format!(
                "{ty} does not support `{op}`, which compares references; \
                 use `{instead}` to compare values"
            ),
            Message::NoReferenceIdentity(None, op, instead) => format!(
                "Temper has no `{op}` for comparing references; use `{instead}` to compare values"
            ),
            Message::TypeFormalBound(formal, actual, bound) => format!(
                "Type formal <{formal}> cannot bind to {actual} which does not fit upper bounds [{bound}]"
            ),
            Message::JoinedApart(formal, a, b) => format!(
                "{formal} is bound to both {a} and {b}, which can't be told apart once joined; give {formal} explicitly"
            ),
            Message::CouldNotInfer(sig, given, context) => {
                format!("Could not infer type actuals for {sig} given {given} in context {context}")
            }
            Message::NoCalleeMatches(inputs, among) => {
                format!("No callee matches inputs [{inputs}] among [{among}]")
            }
            Message::ErrorNotInferred(e) => format!(
                "Cannot infer {e} from this function literal, as its parameters' types need \
                 it; declare its result type, with throws if it may fail"
            ),
            Message::ErrorGivenNever(e, given) => format!(
                "This function literal may fail, but its call gives {e} as {given}; give {e} an \
                 error type, or handle the error in the literal"
            ),
            Message::NotAnErrorType(t) => format!(
                "{t} isn't an error type; throws takes a class or sealed interface that \
                 extends {ERROR_ROOT}"
            ),
            Message::ThrowsRoot => format!(
                "{ERROR_ROOT} is the root of error types; throws takes a class or sealed \
                 interface that extends it"
            ),
            Message::UndeclaredError(place, t, owner) => {
                let (name, handle, declare) = match owner {
                    FailingOwner::Function => {
                        ("this function", "", format!("declare `throws {t}`"))
                    }
                    FailingOwner::Constructor => (
                        "this class's constructor",
                        "",
                        format!("declare `throws {t}` on it"),
                    ),
                    FailingOwner::ImpliedConstructor => (
                        "this class's implied constructor",
                        "",
                        format!("write a constructor that declares `throws {t}`"),
                    ),
                    FailingOwner::Hidden(hidden) => (
                        hidden.member(),
                        " here",
                        format!("make it {}", hidden.method()),
                    ),
                };
                let fix = match place {
                    FailingPlace::Throw => declare,
                    _ => format!("handle it{handle} with orelse or catch, or {declare}"),
                };
                format!("{}, but {name} can't; {fix}", place.fails_with(t))
            }
            Message::UnhandledRootError => format!(
                "Cannot throw {ERROR_ROOT} itself from a function; throw an error of a declared type"
            ),
            Message::TryRequired(call, t) => format!(
                "This {} may fail with {t}; write try before it (or handle it with orelse or \
                 catch)",
                if *call { "call" } else { "await" }
            ),
            Message::TryBeforeAssignment(op, after, whole) => {
                let after = after
                    .as_ref()
                    .map(|a| format!("{a}, or "))
                    .unwrap_or_default();
                format!(
                    "An assignment's target can't be a try, which binds tighter than {op}; \
                     write {after}try do {{ {whole}; }}"
                )
            }
            Message::NotAssignable(op) => {
                format!("{op} can only change a name, a member like a.b, or an index like a[i]")
            }
            Message::TryRequiredAssignment(t, whole) => {
                let block = match whole.as_str() {
                    "…" => "try do { … } around it".to_string(),
                    _ => format!("try do {{ {whole}; }}"),
                };
                format!(
                    "This assignment may fail with {t}; write {block} (or handle it with orelse \
                     or catch after do {{ … }})"
                )
            }
            Message::UselessTry(caught, wrap) => {
                let (handler, whole, part) = match caught {
                    false => ("orelse", "x orelse y", "fallback"),
                    true => ("catch", "x catch (e) { … }", "handler"),
                };
                let wrap = match wrap {
                    true => format!(", or write try ({whole}) to cover the {part}"),
                    false => String::new(),
                };
                format!(
                    "This try marks nothing that propagates, as the {handler} around it \
                     handles its errors; remove try{wrap}"
                )
            }
            Message::JoinPassed(roots) => format!(
                "Cannot throw errors of several libraries, {roots}, from a function, which \
                 throws one type; handle them with orelse or catch, and throw one of its own \
                 there if need be"
            ),
            Message::RootHandled(false) => format!(
                "Can't handle {ERROR_ROOT} itself, as a handler checks the types it catches; \
                 throw an error of a declared type"
            ),
            Message::RootHandled(true) => format!(
                "A generator can't throw {ERROR_ROOT} itself, as its `next()` wraps only known \
                 types; throw an error of a declared type"
            ),
            Message::ErrorMismatch(place, t, allowed) => {
                let fix = match place {
                    FailingPlace::Throw => format!("throw {} instead", with_article(allowed)),
                    _ => format!(
                        "handle it with orelse or catch, and throw {} there if need be",
                        with_article(allowed)
                    ),
                };
                format!(
                    "{}, but this function throws {allowed}; {fix}",
                    place.fails_with(t)
                )
            }
            Message::HiddenFailure(hidden) => {
                let (what, read) = match hidden {
                    HiddenCall::Getter(_) => ("A getter", "a property read has no call"),
                    HiddenCall::Setter(..) => ("A setter", "a property assignment has no call"),
                    HiddenCall::ToString => {
                        ("toString()", "string interpolation calls it with no call")
                    }
                };
                let method = hidden.method();
                format!("{what} can't declare throws, as {read} to mark with try; use {method}")
            }
            Message::GenericErrorType(name) => {
                format!("Error type {name} can't have type parameters")
            }
            Message::GenericHandler(name) => format!(
                "Can't handle generic error type {name} yet; declare `throws {name}` and let it pass"
            ),
            Message::GenericGeneratorError(name) => format!(
                "A generator can't throw generic error type {name} yet, as its `next()` wraps \
                 only known types"
            ),
            Message::UnsealedErrorInterface(name) => {
                format!("Interface {name} extends {ERROR_ROOT}, so it must be sealed")
            }
            Message::TwoErrorParents(name, a, b) => {
                format!("{name} extends two error types, {a} and {b}; an error type extends one")
            }
            Message::ErrorClassExtendsRoot(name) => format!(
                "Class {name} can't extend {ERROR_ROOT} itself; declare a root to extend, a \
                 sealed interface that does, as `sealed interface MyError extends {ERROR_ROOT} {{}}`"
            ),
            Message::ErrorMessageNotString(name) => {
                format!("{name}'s message must be a String, as a field or a getter")
            }
            Message::ErrorCauseDeclared(name) => format!(
                "{name} can't declare cause; an error's cause is set only where it's thrown in \
                 a handler"
            ),
            Message::ImpossibleRttiCheck(from, to) => {
                format!("Runtime type check from {from} to {to} can never succeed")
            }
            Message::IllegalRttiCheck(problem, target, from) => {
                const ERASED: &str = ", because a type argument's run-time type can't be checked";
                let (what, why) = match problem {
                    RttiProblem::Unrelated => ("Unrelated types cannot be targeted", ""),
                    RttiProblem::Actuals => ("Type arguments cannot be introduced", ERASED),
                    RttiProblem::Formals => ("Type parameters cannot be targeted", ERASED),
                    RttiProblem::MayDowncast => (
                        "Types marked @mayDowncastTo(false) cannot be targeted",
                        " because they may not be distinct on all backends",
                    ),
                    RttiProblem::FunInterface => (
                        "@fun interfaces cannot be targeted",
                        ", because backends may make them plain function types",
                    ),
                    RttiProblem::Connected => (
                        "Connected types cannot be targeted",
                        " because multiple Temper types are allowed to connect to the same \
                         backend type",
                    ),
                };
                format!("{what} with is or as runtime type checks{why}: <[{target}]> from {from}")
            }
            Message::UnnecessaryRttiCheck(to, from) => format!(
                "Unnecessary type check to {to} from expression with type {from} which is a subtype"
            ),
            Message::FunNotOther(from, to, conversion) => format!(
                "{} {from} isn't {} {to}; to convert it, write `{conversion}`",
                article(from, true),
                article(to, false)
            ),
            Message::FunNew(name, conversion) => format!(
                "Cannot instantiate abstract type {name}; to convert a function to it, write \
                 `{conversion}`"
            ),
            Message::FunSupertype(kind, name, fun) => {
                format!("{kind} {name} may not extend @fun interface {fun}, a function type")
            }
            Message::UntypedFunLiteral(name, what) => format!(
                "{name} needs a declared @fun interface type, since a function {what} has no \
                 type of its own"
            ),
            Message::FunGenericLiteral => {
                "A generic function literal can't be a value; give apply's types instead"
                    .to_string()
            }
            Message::FunUnwanted(what, wanted) => match wanted {
                Some(wanted) => format!("{what} needs a @fun interface type here, not {wanted}"),
                None => format!(
                    "{what} needs a @fun interface type here: give it one, as in `let p: \
                     Predicate<Int> = …`"
                ),
            },
            Message::FunRefUnsolved(wanted, name, param) => format!(
                "{wanted} doesn't determine {name}'s type parameter {param}; give its type \
                 arguments, as `{name}<…>`"
            ),
            Message::BareFnType(written) => {
                format!("`{written}` isn't a type; use a @fun interface")
            }
            Message::FunInterfaceRule(name, rule) => match rule {
                FunRule::Supertype(t) => {
                    format!("@fun interface {name} may extend only AnyValue, not {t}")
                }
                FunRule::Member(m) => {
                    format!("@fun interface {name} may declare only an apply method, not {m}")
                }
                FunRule::NoApply => format!("@fun interface {name} must declare an apply method"),
                FunRule::Json => {
                    format!("@fun interface {name} may not be @json, which adds members")
                }
                FunRule::NotInterface => {
                    format!("@fun may mark only an interface, not class {name}")
                }
                FunRule::Optional(param) => {
                    format!(
                        "@fun interface {name}'s apply may not have an optional parameter, {param}"
                    )
                }
                FunRule::Body => {
                    format!("@fun interface {name}'s apply is abstract, so it can't have a body")
                }
                FunRule::Recursive(via) => {
                    let through = via
                        .as_ref()
                        .map_or(String::new(), |v| format!(" through {v}"));
                    format!("@fun interface {name}'s signature may not name {name} itself{through}")
                }
            },
            Message::FunMember(t, member) => {
                format!("{t} is a @fun interface, whose only member is apply, not {member}")
            }
            Message::FunApplyUncalled(p) => {
                format!(
                    "{p}.apply is only called, as {p}.apply(…); for the function itself, use `{p}`"
                )
            }
            Message::FunOperator(t, op) => {
                format!("{t} is a @fun interface, whose values don't support infix `{op}`")
            }
            Message::ConnectedMethodDefaults(name) => format!(
                "Method {name} of a connected class can't have default arguments, since host \
                 code implements it directly"
            ),
            Message::UserConnectedClassPartialBodies(name) => format!(
                "Method {name} of a @connected class needs a Temper body, since other methods \
                 have one, and a Temper fallback must be complete"
            ),
            Message::UserConnectedClassBackendsNeedBodies(name) => format!(
                "Method {name} of a @connected class that lists backends needs a Temper body \
                 for the backends not listed"
            ),
            Message::InvalidRegex(why) => format!("Invalid regex: {why}"),
            Message::JsonInterop(text) => text.clone(),
            Message::ContentTag(problem) => format!("content tag reported:{problem}"),
            Message::TestsInRepl => "Tests don't run in the REPL: write them in a library's \
                                     files, and run temper test"
                .into(),
            Message::Unsupported(what) => format!("Not supported yet: {what}"),
            Message::NeverSettled(chain) => format!("Never settled, waiting on {chain}"),
            Message::OutOfSteps(n) => format!("Gave up after {n} steps"),
        }
    }
}

/// "A" or "An" before a type's name, capitalized or not, by its first
/// letter, as "An IntPred" and "a Pred".
fn article(name: &str, capital: bool) -> &'static str {
    let vowel = name.starts_with(['A', 'E', 'I', 'O', 'U', 'a', 'e', 'i', 'o', 'u']);
    match (vowel, capital) {
        (true, true) => "An",
        (true, false) => "an",
        (false, true) => "A",
        (false, false) => "a",
    }
}

/// A type's name after "a" or "an" ([`article`]), unless it reads with
/// its own already, as a function type does: "a function of Int32
/// returning Boolean".
fn with_article(name: &str) -> String {
    match name.starts_with("a ") || name.starts_with("an ") {
        true => name.to_string(),
        false => format!("{} {name}", article(name, false)),
    }
}

/// A `@connected` function or class: which backends use host code, and
/// which its Temper implementation (notes/tmpl/names.md, "Connected
/// declarations").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connected {
    /// The backends it lists, as `@connected(["cpp", "rust"])`, if it
    /// lists any.
    pub backends: Option<Vec<String>>,
    /// A bodiless function's parameters' names, which its type alone
    /// doesn't keep; empty otherwise.
    pub params: Vec<String>,
}

/// The arena for one library build.
#[derive(Debug, Default)]
pub struct Library {
    pub tree: Tree,
    pub names: Names,
    values: Vec<Value>,
    origins: Vec<NodeId>,
    pub files: Vec<File>,
    pub modules: Vec<Module>,
    pub diagnostics: Vec<Diagnostic>,
    /// The first syntax error at each span, by index, which a later error
    /// there folds into ([`Library::report`]).
    syntax_errors: std::collections::HashMap<Span, u32>,
    /// Declares `testServerPort` with this value, as Kotlin Temper does
    /// for its functional tests.
    pub test_server_port: Option<i32>,
    /// The libraries whose names an import can start with, as
    /// `import("other-lib/sub")`, each a name and its root directory
    /// ([`crate::project`]).
    pub libraries: Vec<(String, String)>,
    /// The root of core's library in the compiler's own Temper checkout,
    /// as `lib/core`, when it's loaded ([`crate::project::load_library`]):
    /// its core sources, added after it's set, are core's
    /// ([`Library::in_core`]).
    pub core_root: Option<String>,
    /// The root of std's library when it's the library loaded, from a
    /// Temper checkout's `lib/std` or a copy of the built-in std
    /// ([`crate::project::load_library`]): [`Library::std_root`].
    pub std_dir: Option<String>,
    /// Directories that imports name but that weren't loaded because
    /// they're reached through a symbolic link
    /// ([`crate::project::load_imports`]).
    pub linked_imports: Vec<String>,
    /// A module, by its directory, whose relative imports resolve from
    /// another directory: the REPL's inputs', from the current one.
    pub relative_from: Option<(String, String)>,
    /// Each `@connected` function and class, by its `Let` or `Class`.
    pub connected: std::collections::HashMap<NodeId, Connected>,
    /// Declarations marked `@keep`, which host code may use.
    pub kept: std::collections::HashSet<NodeId>,
    /// Declarations marked `@keepTest`, which tests' host code may use.
    pub kept_for_tests: std::collections::HashSet<NodeId>,
    /// Whether every top-level declaration is kept, as if marked
    /// `@keep`: the REPL's, since any later input may use one.
    pub keep_all: bool,
    /// Regex literals without interpolations, as the calls that compile
    /// them, which the interpreter compiles once and keeps
    /// ([`crate::interp`]): a compiled `Regex` can't change, so each run
    /// of one gives what the first did.
    pub constant_regexes: std::collections::HashSet<NodeId>,
    /// The expressions `try` marks, each where its `try` was, which
    /// typing checks cover what propagates (`Settle::check_tried`).
    pub tried: std::collections::HashSet<NodeId>,
    /// What `x += v`, `m[k]++`, and the like desugared to, whose own
    /// reads and writes of their targets share their spans, for typing
    /// to say where `try` goes when one may fail.
    pub compound_assignments: std::collections::HashSet<NodeId>,
    /// The doc comments and prose paragraphs right before each statement
    /// that has any, by the statement, then by the `Let` or `Class` it
    /// becomes; [`Library::doc_string`] picks what documents it.
    pub doc_comments: std::collections::HashMap<NodeId, Vec<crate::docs::Rem>>,
    next_base: u32,
    next_origin: u32,
}

impl Library {
    pub fn new() -> Library {
        Library::default()
    }

    /// Parses a file and appends its tree, in the module for its directory.
    pub fn add_file(&mut self, path: &str, source: &str, kind: SourceKind) -> FileId {
        let dir = normalize(
            path.rsplit_once('/')
                .map_or(".", |(dir, _)| if dir.is_empty() { "/" } else { dir }),
        );
        let module = match self.modules.iter().position(|m| m.dir == dir) {
            Some(i) => ModuleId(i as u32),
            None => {
                self.modules.push(Module {
                    dir,
                    files: Vec::new(),
                });
                ModuleId(self.modules.len() as u32 - 1)
            }
        };
        self.modules[module.0 as usize]
            .files
            .push(FileId(self.files.len() as u32));
        let parsed = parse(source, kind);
        let ast = build_module(&parsed, Genre::Library);
        let base = self.next_base;
        let origin_base = self.next_origin;
        // Library-wide names for the file's.
        let names: Vec<NameId> = (0..ast.names().len() as u32)
            .map(|i| {
                let id = NameId(i);
                let text = ast.names().get(id);
                if ast.names().is_temporary(id) {
                    self.names.temporary(text)
                } else {
                    self.names.intern(text)
                }
            })
            .collect();
        let node_base = self.tree.len() as u32;
        let tree = ast.tree();
        let mut children = Vec::new();
        for i in 0..tree.len() as u32 {
            let id = NodeId(i);
            let kind = tree.kind(id);
            let data = match kind {
                NodeKind::LeftName | NodeKind::RightName | NodeKind::BuiltinName => {
                    names[tree.data(id) as usize].0
                }
                NodeKind::Value => {
                    let value = match ast.value(id).unwrap() {
                        Value::Symbol(name) => Value::Symbol(names[name.0 as usize]),
                        value => value.clone(),
                    };
                    self.values.push(value);
                    self.values.len() as u32 - 1
                }
                // Error nodes point at diagnostics, appended below.
                NodeKind::Error if tree.data(id) != u32::MAX => {
                    tree.data(id) + self.diagnostics.len() as u32
                }
                _ => tree.data(id),
            };
            children.clear();
            children.extend(tree.children(id).iter().map(|c| NodeId(c.0 + node_base)));
            let span = tree.span(id);
            let span = Span {
                start: span.start + base,
                end: span.end + base,
            };
            self.tree.add_node(kind, span, data, &children);
            self.origins.push(NodeId(ast.origin(id).0 + origin_base));
        }
        for d in ast.diagnostics() {
            let level = match d.level {
                ast::Level::Warn => Level::Warn,
                ast::Level::Error => Level::Error,
            };
            let span = Span {
                start: d.span.start + base,
                end: d.span.end + base,
            };
            if level == Level::Error {
                let index = self.diagnostics.len() as u32;
                self.syntax_errors.entry(span).or_insert(index);
            }
            self.diagnostics.push(Diagnostic {
                level,
                message: Message::Syntax(d.message.clone()),
                span,
            });
        }
        let runs = crate::docs::collect(self, node_base..self.tree.len() as u32);
        self.doc_comments.extend(runs);
        let mut root = NodeId(ast.root().0 + node_base);
        // Code that's one labeled statement is that statement's block;
        // wrap it, so the module's block holds the labeled one.
        let labeled = self
            .tree
            .children(root)
            .first()
            .is_some_and(|&c| self.symbol(c).is_some_and(|s| self.names.get(s) == "label"));
        if labeled {
            root = self.add(NodeKind::Block, self.tree.span(root), 0, &[root], root);
        }
        // One past the end, so an empty span at a file's end is still its.
        self.next_base = base + source.len() as u32 + 1;
        self.next_origin = origin_base + parsed.tree().len() as u32;
        let core = self.is_core_file(path, parsed.source());
        self.files.push(File {
            path: path.to_string(),
            module,
            parsed,
            base,
            origin_base,
            root,
            core,
        });
        FileId(self.files.len() as u32 - 1)
    }

    /// Parses Temper source that the compiler generated, as `@json`'s
    /// members ([`crate::json`]), and adds its tree, every node spanned at
    /// `span` with `like`'s origin, returning its root block. `subst` may
    /// stand a node in for a name node or a symbol, given its kind
    /// (`Value` for a symbol) and text: a resolved name, a value, or a
    /// copy of the user's type. `Err` has the parse's messages, a bug in
    /// what generated the source.
    pub(crate) fn add_fragment(
        &mut self,
        source: &str,
        span: Span,
        like: NodeId,
        subst: &mut dyn FnMut(&mut Library, NodeKind, &str) -> Option<NodeId>,
    ) -> Result<NodeId, String> {
        let parsed = parse(source, SourceKind::Standalone);
        let ast = build_module(&parsed, Genre::Library);
        if !ast.diagnostics().is_empty() {
            let texts: Vec<String> = ast.diagnostics().iter().map(|d| d.message.text()).collect();
            return Err(texts.join("; "));
        }
        let mut temporaries = std::collections::HashMap::new();
        let mut adopt = Adopt {
            ast: &ast,
            span,
            like,
            subst,
            temporaries: &mut temporaries,
        };
        Ok(adopt.node(self, ast.root()))
    }

    /// The directory an import path names from a module: a relative one,
    /// as `./b/`, `../c`, `.`, or `..`, one in the standard library, as
    /// `std/temporal`, under [`Library::std_root`], or one in a library
    /// of [`Library::libraries`], as `other-lib/sub` or `other-lib`, under
    /// its root. `None` for others.
    pub fn import_dir(&self, from: ModuleId, path: &str) -> Option<String> {
        if let Some(rest) = path.strip_prefix("std/") {
            return Some(normalize(&format!("{}/{rest}", self.std_root())));
        }
        let relative =
            matches!(path, "." | "..") || path.starts_with("./") || path.starts_with("../");
        if !relative {
            let (first, rest) = path.split_once('/').unwrap_or((path, ""));
            let (_, root) = self.libraries.iter().find(|(name, _)| name == first)?;
            return Some(normalize(&format!("{root}/{rest}")));
        }
        let dir = &self.modules[from.0 as usize].dir;
        let dir = match &self.relative_from {
            Some((module, base)) if module == dir => base,
            _ => dir,
        };
        Some(normalize(&format!("{dir}/{path}")))
    }

    /// The directory std modules' directories are in: [`stdlib::DIR`],
    /// whether built in or mounted from elsewhere
    /// ([`Sources`](crate::sources::Sources)), or std's own root when
    /// it's the library loaded ([`Library::std_dir`]).
    pub fn std_root(&self) -> &str {
        self.std_dir.as_deref().unwrap_or(stdlib::DIR)
    }

    /// A file's or directory's path from [`Library::std_root`], as
    /// `json/json.temper.md` or `json`, `""` for the root itself, if it's
    /// under it. A root of `.`, std's own as the work root, holds every
    /// relative path but core's.
    pub fn std_path<'p>(&self, path: &'p str) -> Option<&'p str> {
        let root = self.std_root();
        if path == root {
            return Some("");
        }
        if root == "." {
            let outside = std::path::Path::new(path).has_root()
                || path.starts_with("../")
                || path.starts_with(&format!("{}/", corelib::DIR));
            return (!outside).then_some(path);
        }
        path.strip_prefix(root)?.strip_prefix('/')
    }

    /// Whether the source at `pos` is std's, whose `@connected`
    /// declarations work as core's do, unlike a user's.
    pub fn in_std(&self, pos: u32) -> bool {
        let file = self.locate(pos).0;
        let path = &self.files[file.0 as usize].path;
        self.std_path(path).is_some()
    }

    /// Whether the source at `pos` is core's own, read as a library, as
    /// editors and core's checks read it: core declares the builtin
    /// types, as no other library may ([`File::core`]).
    pub fn in_core(&self, pos: u32) -> bool {
        self.files[self.locate(pos).0.0 as usize].core
    }

    /// Whether a file is core's: if its text is one of
    /// [`corelib::SOURCES`], or if it's one of their paths in
    /// [`Library::core_root`], the compiler's own checkout's `lib/core`,
    /// whose text an editor may have changed. No other library is core,
    /// whatever its name or layout. A file with exactly core's text is
    /// core's in any library, as tests and editors settle core's files
    /// from other paths: it can do only what core's own text does, so
    /// this grants nothing to code a user writes.
    fn is_core_file(&self, path: &str, source: &str) -> bool {
        let at_root = |root: &String| {
            let path = std::path::Path::new(path);
            path.parent() == Some(std::path::Path::new(root))
                && (corelib::SOURCES.iter())
                    .any(|(core, _)| path.file_name().is_some_and(|name| name == *core))
        };
        (corelib::SOURCES.iter()).any(|(_, text)| source == *text)
            || self.core_root.as_ref().is_some_and(at_root)
    }

    /// The names declared as `let rx = import(…)` among `nodes`, which
    /// may be module namespaces, or more: any declaration with an
    /// `import(…)` call among its parts. A cheap superset, so settling
    /// looks for `rx.member` only on these names.
    pub fn namespace_names(
        &self,
        nodes: std::ops::Range<u32>,
    ) -> std::collections::HashSet<NameId> {
        let mut names = std::collections::HashSet::new();
        let is_import = |node: NodeId| {
            let tree = &self.tree;
            tree.kind(node) == NodeKind::Call
                && (tree.children(node).first()).is_some_and(|&callee| {
                    tree.kind(callee) == NodeKind::RightName
                        && self
                            .name(callee)
                            .is_some_and(|n| self.names.get(n) == "import")
                })
        };
        for decl in nodes.map(NodeId) {
            if self.tree.kind(decl) != NodeKind::Decl {
                continue;
            }
            let children = self.tree.children(decl);
            let Some((&name, rest)) = children.split_first() else {
                continue;
            };
            if self.tree.kind(name) == NodeKind::LeftName && rest.iter().any(|&c| is_import(c)) {
                names.extend(self.name(name));
            }
        }
        names
    }

    /// The module for a directory, if it's loaded.
    pub fn module_at(&self, dir: &str) -> Option<ModuleId> {
        self.modules
            .iter()
            .position(|m| m.dir == dir)
            .map(|i| ModuleId(i as u32))
    }

    /// The directories that `import("…")` calls name ([`Library::import_dir`])
    /// and that aren't loaded yet, for a driver to load before settling.
    /// A file with a `test(name, body)` call imports `std/testing`, one
    /// with a regex literal, `std/regex`, and one with `@json`,
    /// `std/json`, as Kotlin's.
    pub fn missing_imports(&self) -> Vec<String> {
        let mut missing = Vec::new();
        for i in 0..self.tree.len() as u32 {
            let node = NodeId(i);
            if self.tree.kind(node) != NodeKind::Call {
                continue;
            }
            let path = match *self.tree.children(node) {
                [callee, arg]
                    if self
                        .name(callee)
                        .is_some_and(|n| self.names.get(n) == "import") =>
                {
                    match self.value(arg) {
                        Some(Value::String(path)) => path,
                        _ => continue,
                    }
                }
                [callee, _, _]
                    if self
                        .name(callee)
                        .is_some_and(|n| self.names.get(n) == "test") =>
                {
                    "std/testing"
                }
                [callee, _, _]
                    if self
                        .name(callee)
                        .is_some_and(|n| self.names.get(n) == "rgx") =>
                {
                    "std/regex"
                }
                [callee, decorator, _]
                    if self.name(callee).is_some_and(|n| self.names.get(n) == "@")
                        && self
                            .name(decorator)
                            .is_some_and(|n| self.names.get(n) == "json") =>
                {
                    "std/json"
                }
                _ => continue,
            };
            let module = self.files[self.locate(self.tree.span(node).start).0.0 as usize].module;
            if let Some(dir) = self.import_dir(module, path) {
                if self.module_at(&dir).is_none() && !missing.contains(&dir) {
                    missing.push(dir);
                }
            }
        }
        missing
    }

    /// The source text a span covers.
    pub fn source_text(&self, span: Span) -> &str {
        let (file, start) = self.locate(span.start);
        let end = start as usize + span.end.saturating_sub(span.start) as usize;
        self.files
            .get(file.0 as usize)
            .and_then(|f| f.parsed.source().get(start as usize..end))
            .unwrap_or("")
    }

    /// The source text a span covers, to quote in a message, or `…` if
    /// it's too long or spans lines.
    pub fn source_snippet(&self, span: Span) -> String {
        let text = self.source_text(span);
        match text.len() <= 40 && !text.contains('\n') {
            true => text.to_string(),
            false => "…".to_string(),
        }
    }

    /// Where a library-wide position is, for people: its file's path,
    /// and its line and column, counting from 1, a column in characters.
    pub fn position(&self, pos: u32) -> (&str, usize, usize) {
        let (file, start) = self.locate(pos);
        let Some(file) = self.files.get(file.0 as usize) else {
            return ("", 0, 0);
        };
        let source = file.parsed.source();
        let start = (start as usize).min(source.len());
        let before = source.get(..start).unwrap_or_default();
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
        (&file.path, line, column)
    }

    /// The file a library-wide position is in, and the offset in it.
    pub fn locate(&self, pos: u32) -> (FileId, u32) {
        let i = self
            .files
            .partition_point(|f| f.base <= pos)
            .saturating_sub(1);
        (
            FileId(i as u32),
            pos - self.files.get(i).map_or(0, |f| f.base),
        )
    }

    /// The parse node a node came from, in its file's parse tree.
    pub fn origin(&self, id: NodeId) -> (FileId, NodeId) {
        let global = self.origins[id.0 as usize].0;
        let i = self
            .files
            .partition_point(|f| f.origin_base <= global)
            .saturating_sub(1);
        (FileId(i as u32), NodeId(global - self.files[i].origin_base))
    }

    /// A value node's value.
    pub fn value(&self, id: NodeId) -> Option<&Value> {
        (self.tree.kind(id) == NodeKind::Value).then(|| &self.values[self.tree.data(id) as usize])
    }

    /// A name node's name.
    pub fn name(&self, id: NodeId) -> Option<NameId> {
        matches!(
            self.tree.kind(id),
            NodeKind::LeftName | NodeKind::RightName | NodeKind::BuiltinName
        )
        .then(|| NameId(self.tree.data(id)))
    }

    /// A symbol value's name, as `\else`.
    pub fn symbol(&self, id: NodeId) -> Option<NameId> {
        match self.value(id) {
            Some(Value::Symbol(name)) => Some(*name),
            _ => None,
        }
    }

    /// Adds a node made by a rewrite, with the origin of `like`.
    pub fn add(
        &mut self,
        kind: NodeKind,
        span: Span,
        data: u32,
        children: &[NodeId],
        like: NodeId,
    ) -> NodeId {
        self.origins.push(self.origins[like.0 as usize]);
        self.tree.add_node(kind, span, data, children)
    }

    /// A copy of a subtree, with fresh node ids, sharing values.
    pub fn copy(&mut self, id: NodeId) -> NodeId {
        // A copy of the ids first, since copying each child borrows `self`.
        let kids = self.tree.children(id).to_vec();
        let children: Vec<NodeId> = kids.into_iter().map(|c| self.copy(c)).collect();
        self.add(
            self.tree.kind(id),
            self.tree.span(id),
            self.tree.data(id),
            &children,
            id,
        )
    }

    pub fn add_value(&mut self, value: Value, span: Span, like: NodeId) -> NodeId {
        self.values.push(value);
        let index = self.values.len() as u32 - 1;
        self.add(NodeKind::Value, span, index, &[], like)
    }

    pub fn add_name(&mut self, kind: NodeKind, name: NameId, span: Span, like: NodeId) -> NodeId {
        self.add(kind, span, name.0, &[], like)
    }

    /// Reports a problem, unless it's an error where a syntax error is,
    /// exactly, which already says what's wrong there, as at `catch` in
    /// `catch = 1`: returns that one's index instead.
    pub fn report(&mut self, level: Level, message: Message, span: Span) -> u32 {
        if let Some(&i) = self
            .syntax_errors
            .get(&span)
            .filter(|_| level == Level::Error)
        {
            return i;
        }
        self.diagnostics.push(Diagnostic {
            level,
            message,
            span,
        });
        self.diagnostics.len() as u32 - 1
    }

    /// Rewrites a node into an error node, reporting why.
    pub fn error(&mut self, id: NodeId, message: Message) {
        let index = self.report(Level::Error, message, self.tree.span(id));
        self.tree.replace(id, NodeKind::Error, index, &[]);
    }

    /// The message an error node carries.
    pub fn error_text(&self, id: NodeId) -> String {
        match self.diagnostics.get(self.tree.data(id) as usize) {
            Some(d) => d.message.text(),
            None => "Malformed code".to_string(),
        }
    }
}

/// Copying a generated fragment's tree into a library's
/// ([`Library::add_fragment`]).
struct Adopt<'a> {
    ast: &'a ast::Ast,
    span: Span,
    like: NodeId,
    subst: &'a mut dyn FnMut(&mut Library, NodeKind, &str) -> Option<NodeId>,
    /// The fragment's temporaries, each one of the library's.
    temporaries: &'a mut std::collections::HashMap<NameId, NameId>,
}

impl Adopt<'_> {
    fn name(&mut self, lib: &mut Library, id: NameId) -> NameId {
        let text = self.ast.names().get(id);
        if self.ast.names().is_temporary(id) {
            *self
                .temporaries
                .entry(id)
                .or_insert_with(|| lib.names.temporary(text))
        } else {
            lib.names.intern(text)
        }
    }

    fn node(&mut self, lib: &mut Library, id: NodeId) -> NodeId {
        let tree = self.ast.tree();
        let kind = tree.kind(id);
        let (span, like) = (self.span, self.like);
        match kind {
            NodeKind::LeftName | NodeKind::RightName | NodeKind::BuiltinName => {
                let name = NameId(tree.data(id));
                let text = self.ast.names().get(name);
                if let Some(node) = (self.subst)(lib, kind, text) {
                    return node;
                }
                let name = self.name(lib, name);
                return lib.add_name(kind, name, span, like);
            }
            NodeKind::Value => {
                let value = match self.ast.value(id).unwrap() {
                    Value::Symbol(name) => {
                        let text = self.ast.names().get(*name);
                        if let Some(node) = (self.subst)(lib, kind, text) {
                            return node;
                        }
                        Value::Symbol(self.name(lib, *name))
                    }
                    value => value.clone(),
                };
                return lib.add_value(value, span, like);
            }
            _ => {}
        }
        let kids = tree.children(id).to_vec();
        let children: Vec<NodeId> = kids.into_iter().map(|c| self.node(lib, c)).collect();
        lib.add(kind, span, tree.data(id), &children, like)
    }
}

/// A path with `.` and `..` parts resolved and no trailing `/`, as far as
/// that can be done from the text: `a/./b/../c/` is `a/c`.
pub(crate) fn normalize(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|&p| p != "..") => {
                parts.pop();
            }
            ".." if absolute => {}
            part => parts.push(part),
        }
    }
    match (absolute, parts.is_empty()) {
        (true, _) => format!("/{}", parts.join("/")),
        (false, true) => ".".to_string(),
        (false, false) => parts.join("/"),
    }
}

/// A name with its first letter in upper case, as `Percent` in
/// `getPercent`.
fn capitalized(name: &str) -> String {
    let mut chars = name.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}
