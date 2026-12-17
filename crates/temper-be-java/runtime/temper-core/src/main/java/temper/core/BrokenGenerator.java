package temper.core;

/**
 * What a generator's {@code get()}, Temper's {@code next()}, throws when
 * its body throws a declared error, which is its cause; the generator is
 * done after. It has no fields.
 */
@SuppressWarnings("serial")
public final class BrokenGenerator extends CoreException {
    public BrokenGenerator() {
        super("broken generator");
    }
}
