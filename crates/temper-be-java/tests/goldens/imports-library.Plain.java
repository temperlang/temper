package imports_library;

import java.util.function.Function;
import modules.Plainly;

public final class Plain implements Plainly {
    public final String s;

    public Plain(String s) {
        this.s = s;
    }

    public String apply(Function<String, String> f) {
        return f.apply(this.s) + "p";
    }

    public String getS() {
        return this.s;
    }
}
