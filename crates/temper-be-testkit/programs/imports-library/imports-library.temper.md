# Imports a library

Imports another library by its name, `modules`, and one of its modules
by its path there; a library's tests import std's `testing` the same way.
And from `renamed`, exports whose names backends' namings change, each
spelled as `renamed`'s own naming spelled it.

    let { sum } = import("modules");
    let { twice, base } = import("modules/helpers");

    export let both(n: Int): Int { sum(n) + twice(n) + base }

    console.log("both ${both(2).toString()}");

Another library's class's `@operator("==")` method, which `==` calls,
with a nullable side too.

    let { Ratio, ratioOf } = import("modules/core");
    let third = new Ratio(1, 3);
    console.log("ratio ${third == new Ratio(3, 9)} ${ratioOf(2, 6) == third} ${ratioOf(1, 0) == third}");

Another library's `@fun` interface, as a parameter's type here.

    let { Rule, applied } = import("modules/helpers");
    export let viaRule(rule: Rule): Int { applied(rule, 1) }
    let ruledBy = viaRule { (x: Int): Int => x * 5 };
    console.log("viaRule ${ruledBy.toString()}");

And a call of another library's function, in an `if`'s branch, given a
module `var` that its callback reassigns, which is the argument's value
when the call begins.

    let { keptText } = import("modules/helpers");
    var going = true;
    var spoken = "spoken ${ruledBy.toString()}";
    let keptThere = if (going) {
      keptText(spoken) { (): Void => spoken = "z"; }
    } else {
      "none"
    };
    console.log("keptText ${keptThere} ${spoken}");

And where nothing here names it: locals of `ruleOf`'s results, alone
and in a list, whose types backends write by its name there.

    let { ruleOf } = import("modules/helpers");
    let added = ruleOf(2);
    let rules = [added, ruleOf(3)];
    console.log("ruleOf ${added(1).toString()} ${applied(rules[1], 1).toString()}");

    let { lambda, native, Checked, Builtins } = import("renamed");
    let checked = new Checked(lambda(native));
    console.log(
      "renamed ${checked.delete().toString()} ${checked.local.toString()} ${checked.end.toString()}"
    );
    let b = new Builtins(4);
    console.log(
      "builtins ${b.hash.toString()} ${b.get(1).toString()} ${b.set(3).toString()} ${b.map(5).toString()} ${b.format()} ${b.int.toString()} ${b.later().toString()}"
    );
    console.log(b.print());

```log
hello, helpers from deep
hello, modules from deep
sum 17
share 3 42
own, state 1 engine 4 parts 5
calls 0
calls now 3
ruled 7
true true true
both 29
ratio true true false
viaRule 5
keptText spoken 5 z
ruleOf 3 4
renamed 6 5 3
builtins 4 5 6 6 #4 40 41
print 7
```
