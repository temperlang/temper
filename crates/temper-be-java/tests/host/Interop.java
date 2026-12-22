package interop;

import async_turns.AsyncTurnsGlobal;
import async_turns.Risky;
import async_turns.Tick;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.IntFunction;
import java.util.function.IntPredicate;
import java.util.function.Predicate;
import java.util.stream.Collectors;
import nullable_generics.Box;
import nullable_generics.Cell;
import nullable_generics.IntMaybe;
import nullable_generics.Making;
import nullable_generics.Mixed;
import nullable_generics.NullableGenericsGlobal;
import nullable_generics.Pile;
import temper.core.Core;
import temper.core.Generator;
import temper.core.Nullable;

/**
 * Host code using the generated {@code async_turns} package the standard
 * way, for {@code functional.rs}'s {@code runs}: it prints a line per
 * check, which the test compares with what it expects; then it uses
 * {@code nullable_generics} as every backend's host test does. javac
 * compiles it with generated code's lints.
 */
public final class Interop {
    private Interop() {}

    /**
     * Runs the checks.
     *
     * @param args unused
     * @throws ClassNotFoundException never, as the class is generated
     */
    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            // Its top-level code logs, and starts its async blocks.
            Class.forName("async_turns.AsyncTurnsGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.waitUntilTasksComplete();

        // A generated promise is a CompletableFuture.
        System.out.println("join " + AsyncTurnsGlobal.later(1).join());
        System.out.println("thenApply " + AsyncTurnsGlobal.later(2).thenApply(x -> x + 1).join());

        // Blocking inside a turn, before the promise settles, throws.
        Core.beginTopLevel();
        try {
            CompletableFuture<Integer> unsettled = AsyncTurnsGlobal.later(4);
            Core.getPromiseResult(unsettled);
            System.out.println("in a turn: returned");
        } catch (IllegalStateException e) {
            System.out.println("in a turn: " + String.valueOf(e.getMessage()).contains("would deadlock"));
        } finally {
            Core.endTopLevel();
        }

        // A for-each loop steps a generator. Its callback's type, a
        // library's fun interface, is a Java interface of its name.
        List<Integer> seen = new ArrayList<>();
        Tick each = seen::add;
        for (Optional<? super Object> ignored : AsyncTurnsGlobal.ticks(3, each)) {
            // Each step reports through the callback.
        }
        System.out.println("for-each " + seen);

        // A core role name is the JDK's interface of that meaning, and of
        // primitive type arguments, its primitive one: `Predicate<Int>` is
        // an `IntPredicate`.
        IntPredicate big = i -> i > 1;
        System.out.println("passing " + AsyncTurnsGlobal.passing(List.of(1, 2, 3), big)
            + " " + AsyncTurnsGlobal.passing(List.of(1, 2, 3), i -> i == 2));

        // A nullable role is the JDK's boxed interface, which may be null;
        // `Comparator<Int>` is `java.util.Comparator`; a generic role is
        // `Function<T, R>`; a role Temper makes is called as the JDK's.
        Predicate<Integer> odd = i -> i % 2 == 1;
        Comparator<Integer> down = Comparator.reverseOrder();
        Function<Integer, String> tag = i -> "#" + i;
        IntPredicate aboveOne = AsyncTurnsGlobal.above(1);
        System.out.println("shapes " + AsyncTurnsGlobal.keptOr(List.of(1, 2, 3), odd)
            + " " + AsyncTurnsGlobal.keptOr(List.of(1, 2, 3), null)
            + " " + AsyncTurnsGlobal.orderedBy(List.of(2, 3, 1), down)
            + " " + AsyncTurnsGlobal.mappedAll(List.of(1, 2), tag)
            + " " + aboveOne.test(2) + " " + aboveOne.test(1));

        // An `orelse` around a callback that may bubble also catches what
        // the host's function throws, as its own failure (RFC 667's F10
        // `host-function-types`).
        Risky fails = n -> {
            throw new IllegalStateException("host");
        };
        System.out.println("guarded " + AsyncTurnsGlobal.guarded(n -> n * 3, 2)
            + " " + AsyncTurnsGlobal.guarded(fails, 2));

        // A generator stepped again after a failed step is done.
        Generator<Optional<? super Object>> g = AsyncTurnsGlobal.ticks(3, i -> {
            if (i == 1) {
                throw new IllegalArgumentException("boom");
            }
        });
        g.get();
        try {
            g.get();
        } catch (IllegalArgumentException e) {
            System.out.println("failed step");
        }
        g.get();
        System.out.println("then done " + g.getDone());

        // A for-each loop takes a lazy generator's values, and stops early.
        List<String> fib = new ArrayList<>();
        for (int n : AsyncTurnsGlobal.fibonacci()) {
            if (fib.size() == 8) {
                break;
            }
            fib.add(Integer.toString(n));
        }
        System.out.println("fibonacci " + String.join(",", fib));
        List<String> steps = new ArrayList<>();
        for (int n : AsyncTurnsGlobal.collatz(7)) {
            steps.add(Integer.toString(n));
        }
        System.out.println("collatz " + String.join(",", steps));
        Core.waitUntilTasksComplete();

        nullables();
    }

    private static String shown(List<?> ls) {
        return ls.stream().map(String::valueOf).collect(Collectors.joining(","));
    }

    private static @Nullable Integer halve(int i) {
        return i % 2 == 0 ? i / 2 : null;
    }

    /**
     * {@code nullable_generics}, as every backend's host test uses it
     * ({@code host_nullables_expected} in the testkit): a nullable is a
     * {@code @Nullable} reference, and a function a lambda or method
     * reference for a functional interface, a JDK one for a core role, as
     * {@code IntFunction} for {@code Mapper<Int, Int?>}.
     *
     * @throws ClassNotFoundException never, as the class is generated
     */
    private static void nullables() throws ClassNotFoundException {
        // Its top-level code logs.
        Class.forName("nullable_generics.NullableGenericsGlobal");

        // A host's lists with nulls, and a list of them read back.
        List<@Nullable Integer> ints = Arrays.asList(null, 2);
        List<@Nullable String> strs = Arrays.asList("a", null);
        System.out.println("lists " + NullableGenericsGlobal.pick(1, ints) + " "
            + NullableGenericsGlobal.pick("b", strs) + " "
            + NullableGenericsGlobal.compact(ints).size() + " "
            + shown(new Box<>(4).all()) + " " + shown(new Box<>("s").all()));

        // A host's list, which `fill` adds a null to.
        List<@Nullable Integer> built = new ArrayList<>(List.of(1));
        NullableGenericsGlobal.fill(built);
        System.out.println("builder " + shown(built));

        // A host's map with a null, and a pair's read back.
        Map<String, @Nullable Integer> counts = new LinkedHashMap<>();
        counts.put("a", null);
        counts.put("b", 3);
        Entry<Integer, @Nullable String> pair = NullableGenericsGlobal.pairUp(1, "x");
        System.out.println(
            "maps " + NullableGenericsGlobal.total(counts) + " " + pair.getKey() + " " + pair.getValue());

        // A generic function type's `T?` is a `@Nullable T`, given and got.
        Function<Integer, @Nullable Integer> doubleSmall = i -> i > 2 ? null : i * 2;
        Function<Integer, @Nullable Integer> keeps = NullableGenericsGlobal.maker(7, true);
        Function<Integer, @Nullable Integer> drops = NullableGenericsGlobal.maker(7, false);
        System.out.println("generic " + NullableGenericsGlobal.tryMap(3, doubleSmall) + " "
            + NullableGenericsGlobal.tryMap(2, doubleSmall) + " " + keeps.apply(1) + " "
            + drops.apply(1));

        // A `@fun` interface's own `Int?` is a `@Nullable Integer` too, as
        // a core role's is, whose JDK interface takes an `int`.
        IntMaybe halves = Interop::halve;
        IntFunction<@Nullable Integer> halveRole = Interop::halve;
        System.out.println("callbacks " + NullableGenericsGlobal.applyOr(4, halves) + " "
            + NullableGenericsGlobal.applyOr(3, i -> halve(i)) + " "
            + NullableGenericsGlobal.mapIntOr(6, halveRole) + " "
            + NullableGenericsGlobal.mapIntOr(5, Interop::halve));

        // A nullable function value is a `@Nullable` reference.
        @Nullable IntMaybe made = NullableGenericsGlobal.makeMaybe(1);
        System.out.println("nullable functions " + NullableGenericsGlobal.callOr(null, 8) + " "
            + NullableGenericsGlobal.callOr(halves, 8) + " "
            + NullableGenericsGlobal.callOr(halves, 5) + " "
            + (made == null ? "none" : made.apply(6)) + " "
            + (NullableGenericsGlobal.makeMaybe(0) == null));

        // Lists of callbacks, a `@fun` interface's own and a generic one's.
        List<IntMaybe> callbacks = List.of(halves, i -> null);
        List<Mixed<String>> mixers = List.of(s -> s == null ? null : 1);
        System.out.println("callback lists " + NullableGenericsGlobal.applyAll(4, callbacks) + " "
            + NullableGenericsGlobal.applyMixed("a", mixers) + " "
            + NullableGenericsGlobal.<String>applyMixed(null, mixers));

        // A host's implementation of an interface with a `T?` in a type
        // argument, a lambda for its one method.
        Pile<Integer> pile = () -> Arrays.asList(1, null);
        System.out.println("pile " + NullableGenericsGlobal.present(pile));

        // A nullable formal's values are {@code @Nullable V}: null or a
        // value, never a nested option. A {@code Cell<String?>} is a
        // {@code Cell<String>}.
        @Nullable String either = NullableGenericsGlobal.eitherOr(null, "b");
        @Nullable String neither = NullableGenericsGlobal.<String>eitherOr(null, null);
        Cell<String> cell = new Cell<>(null);
        @Nullable String wasHeld = cell.getHeld();
        cell.setHeld("c");
        System.out.println("nullable formals " + either + " "
            + NullableGenericsGlobal.eitherOr("a", "b") + " " + neither + "," + wasHeld + " "
            + cell.getHeld());

        // A {@code List<Int>}'s items are {@code Integer}s, which may be
        // null, so checks of them stay, as do those of a generic
        // {@code Predicate<Integer>}'s parameter.
        List<Integer> holey = Arrays.asList(null, 2);
        System.out.println("checks " + NullableGenericsGlobal.firstIsNull(holey) + " "
            + NullableGenericsGlobal.anyNull(holey));

        // A generic {@code @fun} interface's result is an {@code Integer}
        // too, so a check of it stays.
        Making<Integer> unmade = () -> holey.get(0);
        System.out.println("made " + NullableGenericsGlobal.madeNull(unmade));
    }
}
