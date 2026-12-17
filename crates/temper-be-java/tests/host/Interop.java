package interop;

import async_turns.AsyncTurnsGlobal;
import async_turns.Odd;
import async_turns.Risky;
import async_turns.Tick;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.IntPredicate;
import java.util.function.Predicate;
import temper.core.Core;
import temper.core.Generator;

/**
 * Host code using the generated {@code async_turns} package the standard
 * way, for {@code functional.rs}'s {@code runs}: it prints a line per
 * check, which the test compares with what it expects. javac compiles it
 * with generated code's lints.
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

        // An `orelse` around a callback that may fail catches what the
        // host's function throws where it's the error the callback's
        // interface declares (`Odd`, from `halve`), as its own failure
        // (RFC 667's F10 `host-function-types`); a host's own exception
        // would pass it.
        Risky fails = n -> AsyncTurnsGlobal.halve(3);
        System.out.println("guarded " + AsyncTurnsGlobal.guarded(n -> n * 3, 2)
            + " " + AsyncTurnsGlobal.guarded(fails, 2));

        // A generator stepped again after a failed step is done; a host
        // exception from its body passes as it is, no BrokenGenerator.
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

        // A declared error is an exception of its own class.
        try {
            System.out.println("halve returned " + AsyncTurnsGlobal.halve(3));
        } catch (Odd e) {
            System.out.println("halve " + AsyncTurnsGlobal.halve(8) + " caught");
        }
        Core.waitUntilTasksComplete();
    }
}
