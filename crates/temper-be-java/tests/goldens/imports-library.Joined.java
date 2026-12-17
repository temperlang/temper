package imports_library;

import java.util.function.Function;
import modules.Applies;
import modules.On;

public final class Joined implements Applies, On<Function<String, String>> {
    public final String s;

    public Joined(String s) {
        this.s = s;
    }

    public String apply(Function<String, String> f) {
        return f.apply(this.s) + "j";
    }

    public String getS() {
        return this.s;
    }
}
