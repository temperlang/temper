package sealed_types;

import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class SealedTypesGlobal {
    private SealedTypesGlobal() {}

    public static String show(Expr e) {
        String shown = e instanceof Lit ? ((Lit) e).getText() : e instanceof Add ? "(" + show(((Add) e).left) + " + " + show(((Add) e).right) + ")" : Core.throwAssertionError("panic");
        return shown;
    }

    public static String litKind(Lit lit) {
        String kind = lit instanceof Num ? "num" : lit instanceof Str ? "str" : Core.throwAssertionError("panic");
        return kind;
    }

    public static <T extends @Nullable Object> int leaves(Tree<T> tree) {
        int count = tree instanceof Leaf ? 1 : tree instanceof Fork ? leaves(((Fork<T>) tree).left) + leaves(((Fork<T>) tree).right) : 0;
        return count;
    }

    public static List<Token> tokens() {
        return List.<Token>of(new Word("a"), new Space(), new Word("b"));
    }

    public static ColorEnum colors() {
        return new ColorEnum(List.<Color>of(new Red(), new Blue()));
    }

    static String kindOf(Expr e) {
        if (e instanceof Lit) {
            return "lit";
        } else {
            return "other";
        }
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("sealed_types"));
        Add sum = new Add(new Num(1), new Add(new Str("two"), new Num(3)));
        console.log(show(sum));
        console.log(litKind(new Num(4)) + " " + litKind(new Str("x")));
        console.log(kindOf(new Num(5)) + " " + kindOf(sum));
        Fork<Integer> tree = new Fork<Integer>(new Leaf<Integer>(1), new Fork<Integer>(new Pin(2), new Leaf<Integer>(3)));
        console.log("leaves " + leaves(tree));
        String text = "";
        {
            List<Token> list = tokens();
            int length = list.size();
            int i = 0;
            while (i < length) {
                Token t = Core.listGet(list, i);
                i = i + 1;
                text = text + t.getText();
            }
        }
        console.log("tokens '" + text + "'");
        String names = "";
        {
            List<Color> list2 = colors().colors;
            int length2 = list2.size();
            int i2 = 0;
            while (i2 < length2) {
                Color c = Core.listGet(list2, i2);
                i2 = i2 + 1;
                names = names + " " + c.getName();
            }
        }
        console.log("colors" + names);
    }
}
