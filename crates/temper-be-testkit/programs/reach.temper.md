# Reach

What only tests reach, and what nothing does, as tmpl's
`reach::partition` splits a program, which backends run as tests. What
only tests reach: a function, a class and the interface it implements,
a module `let` computed from the library's, a module `var` the test and
a test-only function write, a function that does, and test data: lists
of a class's instances, by constructor and object literal (one taking a
field's default), which its init sets before the test runs. A library
value only tests read (`checked`, whose initializer calls a function,
so it runs in the library's init), and a library `var` that the library
writes and a test sets. What nothing reaches: a function, a class, an
interface, a module `let`, and an instance of the test data's class.
Each backend keeps what only tests reach where only its tests are, and
writes nothing of what nothing reaches; the test passes only if the
test-only values are set before it runs, and if it sees and sets the
library's own. The log is what the interpreter gives.

    export let shown(n: Int): Int {
      shownCount += 1;
      n + base
    }
    let base = 1;
    var shownCount = 0;

    let forTests(n: Int): Int { n * testFactor }
    let testFactor = base * 2;
    var testCount = 0;
    interface TestShape { area(): Int; }
    class TestSquare(public side: Int) extends TestShape {
      public area(): Int { side * side }
    }
    let addArea(shape: TestShape): Void {
      testCount = testCount + shape.area();
    }
    let checked = shown(2);
    class TestPair(public n: Int, public twice: Int = n * 2) {}
    let testPairs: List<TestPair> = [new TestPair(1, 2), { n: 3 }];
    let testPairGroups: List<List<TestPair>> = [testPairs, [new TestPair(-4, -8)]];

    let unreachedFunction(): Int { 3 }
    class UnreachedClass {}
    interface UnreachedInterface {}
    let unreachedValue = 4;
    let unreachedPair = new TestPair(5, 10);

    console.log("shown ${shown(1).toString()}");

    test("test parts") {
      let shape: TestShape = new TestSquare(forTests(2));
      addArea(shape);
      testCount = testCount + shape.area();
      assert(testCount == 32);
      assert(checked == 3);
      assert(shownCount == 2);
      shownCount = 0;
      shown(0);
      assert(shownCount == 1);
      var pairs = 0;
      for (let group of testPairGroups) {
        for (let pair of group) {
          assert(pair.twice == pair.n * 2);
          pairs += 1;
        }
      }
      assert(pairs == 3);
    }

```log
shown 2
```
