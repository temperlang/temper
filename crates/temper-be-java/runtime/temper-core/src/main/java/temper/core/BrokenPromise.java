package temper.core;

/**
 * What awaiting a broken promise throws. It has no fields: a broken
 * promise doesn't say why, though what broke it, a host's exception, is
 * its cause.
 */
@SuppressWarnings("serial")
public final class BrokenPromise extends CoreException {
    public BrokenPromise() {
        super("broken promise");
    }
}
