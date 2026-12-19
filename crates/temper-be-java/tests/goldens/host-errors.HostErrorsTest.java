package host_errors;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.List;
import java.util.function.Function;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.BrokenGenerator;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.CoreException;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.LateInit;
import temper.core.Nullable;
import temper.std.regex.CodePoints;
import temper.std.regex.Regex;
import temper.std.testing.Test;

public final class HostErrorsTest {
    static final Console console;

    static int at(int i) throws Oops {
        if (i == 99) {
            throw new Oops();
        }
        return i;
    }

    static List<Integer> built() {
        List<Integer> lb = new ArrayList<>();
        lb.add(1);
        return lb;
    }

    static int read(List<Integer> ls, int i) throws Oops {
        return Core.listGet(ls, at(i));
    }

    static int write(List<Integer> lb, int i) throws Oops {
        Core.listSet(lb, at(i), 3);
        return lb.size();
    }

    static int insert(List<Integer> lb, int i) throws Oops {
        Core.listAdd(lb, 2, at(i));
        return lb.size();
    }

    static int removeLast(List<Integer> lb, int i) throws Oops {
        at(i);
        return Core.listRemoveLast(lb);
    }

    static int removeFirst(Deque<Integer> d, int i) throws Oops {
        at(i);
        return Core.dequeRemoveFirst(d);
    }

    static int sum(List<Integer> ls, int i) throws Oops {
        at(i);
        return Core.listedReduceInt(ls, (a, b) -> a + b);
    }

    static int codeAt(String s, int i) throws Oops {
        at(i);
        return Core.stringGet(s, s.length());
    }

    static String replaced(int i) throws Oops {
        at(i);
        return new Regex(new CodePoints("b")).replace("abc", match -> Core.listGet(List.<String>of("x"), i));
    }

    static int divided(int n) throws Oops {
        at(n);
        return Core.div(10, n);
    }

    static int remainder(int n) throws Oops {
        at(n);
        return Core.mod(10, n);
    }

    static Generator<Integer> generated(Supplier<Generator<Integer>> make) {
        return make.get();
    }

    static {
        HostErrorsGlobal.initStatics();
        console = Core.getConsole(Logger.getLogger("host_errors"));
    }

    @org.junit.jupiter.api.Test
    public void listRead() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int r;
            try {
                r = read(List.<Integer>of(1, 2), 5);
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void listReadAtTheEnd() {
        Test test = new Test();
        Throwable failure = null;
        try {
            List<Integer> ls = List.<Integer>of(1, 2);
            int r;
            try {
                r = read(ls, ls.size());
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void negativeIndex() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int r;
            try {
                r = read(built(), -1);
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void set() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int r;
            try {
                r = write(built(), 5);
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void setAtTheEnd() {
        Test test = new Test();
        Throwable failure = null;
        try {
            List<Integer> lb = built();
            int r;
            try {
                r = write(lb, lb.size());
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void insert() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int r;
            try {
                r = insert(built(), 5);
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void insertPastTheEnd() {
        Test test = new Test();
        Throwable failure = null;
        try {
            List<Integer> lb = built();
            int r;
            try {
                r = insert(lb, lb.size() + 1);
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void insertAtTheEndAppends() {
        Test test = new Test();
        Throwable failure = null;
        try {
            List<Integer> lb = built();
            int n;
            try {
                n = insert(lb, lb.size());
            } catch (Oops ignored) {
                n = -1;
            }
            test.assert_(n == 2 && Core.listGet(lb, 1) == 2, () -> "didn't append");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void removeLast() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int r;
            try {
                r = removeLast(new ArrayList<>(), 0);
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void removeFirst() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int r;
            try {
                r = removeFirst(new ArrayDeque<>(), 0);
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void reduce() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int r;
            try {
                r = sum(List.<Integer>of(), 0);
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void stringRead() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int r;
            try {
                r = codeAt("ab", 0);
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void replaceCallback() {
        Test test = new Test();
        Throwable failure = null;
        try {
            String r;
            try {
                r = replaced(3);
            } catch (Oops ignored) {
                r = "";
            }
            test.assert_(!r.equals(""), () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void divisionByZero() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int r;
            try {
                r = divided(0);
            } catch (Oops ignored) {
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void divisionByZeroInAGenericCall() {
        Test test = new Test();
        Throwable failure = null;
        try {
            List<Integer> d;
            try {
                d = Core.listMapObjToInt(List.<String>of("0"), t -> divided(Core.stringToInt(t)));
            } catch (Problem | CoreException ignored) {
                d = List.<Integer>of(-1);
            }
            test.assert_(Core.listGet(d, 0) != -1, () -> "caught");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void remainderByZero() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int r;
            try {
                r = remainder(0);
            } catch (Oops e) {
                console.log("caught " + Core.errorMessage(e));
                r = -1;
            }
            test.assert_(r != -1, () -> "caught");
        } catch (Throwable e2) {
            failure = e2;
            throw e2;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void failedCast() {
        Test test = new Test();
        Throwable failure = null;
        try {
            List<Shape> shapes = List.<Shape>of(new Square(2), new Circle());
            int total;
            try {
                int side = Core.cast(Square.class, Core.listGet(shapes, 1)).side;
                total = Core.stringToInt("2") + at(side);
            } catch (CoreException | Problem e) {
                console.log("caught " + Core.errorMessage(e));
                total = -1;
            }
            test.assert_(total != -1, () -> "caught");
        } catch (Throwable e2) {
            failure = e2;
            throw e2;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void generatorStep() {
        Test test = new Test();
        Throwable failure2 = null;
        try {
            Supplier<Generator<Integer>> fn = () -> {
                class CaseIndexCell {
                    int value;
                }
                final CaseIndexCell caseIndex = new CaseIndexCell();
                caseIndex.value = 0;
                class LsCell {
                    @LateInit List<Integer> value;
                }
                final LsCell ls = new LsCell();
                class CaughtCell {
                    @LateInit Oops value;
                }
                final CaughtCell caught = new CaughtCell();
                Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                    while (true) {
                        int caseIndexLocal = caseIndex.value;
                        caseIndex.value = -1;
                        switch (caseIndexLocal) {
                            case 0:
                                ls.value = List.<Integer>of(1);
                                caseIndex.value = 4;
                                break;
                            case 1:
                                throw Core.withCause(new BrokenGenerator(), Core.requireNonNull(caught.value));
                            case 2:
                                caseIndex.value = 3;
                                return new ValueResult<>(-1);
                            case 3:
                                try {
                                    throw new Oops();
                                } catch (Oops failure) {
                                    caught.value = failure;
                                    caseIndex.value = 1;
                                    continue;
                                }
                            case 4:
                                caseIndex.value = 5;
                                return new ValueResult<>(Core.listGet(ls.value, 0));
                            case 5:
                                caseIndex.value = 6;
                                return new ValueResult<>(Core.listGet(ls.value, 5));
                            case 6:
                                try {
                                    throw new Oops();
                                } catch (Oops ignored) {
                                    caseIndex.value = 2;
                                    continue;
                                }
                            default:
                                return DoneResult.get();
                        }
                    }
                };
                return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
            };
            Generator<Integer> outOfBounds = generated(fn);
            try {
                outOfBounds.get();
            } catch (BrokenGenerator ignored2) {
            }
            @Nullable Result<Integer> r;
            try {
                r = outOfBounds.get();
            } catch (BrokenGenerator e) {
                console.log("caught " + Core.errorMessage(e));
                r = null;
            }
            test.assert_(r != null, () -> "caught");
        } catch (Throwable e2) {
            failure2 = e2;
            throw e2;
        } finally {
            Core.endTest(failure2, test::softFailToHard);
        }
    }
}
