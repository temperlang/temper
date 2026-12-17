# Function types

Core names the roles that its callbacks play, as `@fun` interfaces: a
function type is a named interface with one `apply` method. A function
literal, or a reference to a declared function or method, takes the
interface its place wants, so callers rarely write these names:
`ls.filter { x => x > 0 }` passes a [snippet/type/Predicate].

Two interfaces are different types even where their methods match, so
`Predicate(isBig)` converts a value `isBig` of another interface that
fits to a *Predicate*. Libraries use these names or declare their own.

A result of [snippet/type/Void] has names of its own,
[snippet/type/Consumer] and [snippet/type/EntryConsumer], so the other
names' results are values.

Each fails as its last type parameter, *E*, says: a callback may throw
an error type, and core's methods that take one fail as it does, if it
may. A type may leave *E* out, as `Mapper<Int, String>`, which can't
fail; a call infers it, so `ls.map { x => x * 2 }` can't fail either.

## Mapper

*Mapper* makes a value from an item, as [snippet/type/Listed]'s *map*
does from each element.

    @fun export interface Mapper<T, R extends AnyValue, E>(item: T): R throws E;

## Predicate

*Predicate* says whether an item passes a test, as [snippet/type/Listed]'s
*filter* keeps the elements that pass.

    @fun export interface Predicate<T, E>(item: T): Boolean throws E;

## Comparator

*Comparator* orders two items: less than zero if *left* comes first,
zero if they're equal, and greater than zero if *right* comes first.

    @fun export interface Comparator<T, E>(left: T, right: T): Int throws E;

## Accumulator

*Accumulator* combines what's accumulated so far with an item, as
[snippet/type/Listed]'s *reduceFrom* does with each element.

    @fun export interface Accumulator<A extends AnyValue, T, E>(accumulated: A, item: T): A throws E;

## Consumer

*Consumer* does something with an item, as [snippet/type/Listed]'s
*forEach* does with each element.

    @fun export interface Consumer<T, E>(item: T): Void throws E;

## Supplier

*Supplier* makes a value when asked, as a message that's built only when
needed.

    @fun export interface Supplier<T extends AnyValue, E>(): T throws E;

## EntryMapper

*EntryMapper* makes a value from a map's key and value, as
[snippet/type/Map]'s *toListWith* does from each entry.

    @fun export interface EntryMapper<K, V, R extends AnyValue, E>(key: K, value: V): R throws E;

## EntryConsumer

*EntryConsumer* does something with a map's key and value, as
[snippet/type/Map]'s *forEach* does with each entry.

    @fun export interface EntryConsumer<K, V, E>(key: K, value: V): Void throws E;
