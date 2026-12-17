package imports_library;

import java.util.function.Function;
import modules.Again;
import modules.Applies;

public final class Chained implements Again, Applies {
    public final String s;

    public Chained(String s) {
        this.s = s;
    }

    public String apply(Function<String, String> f) {
        return f.apply(this.s) + "c";
    }

    public String getS() {
        return this.s;
    }
}
