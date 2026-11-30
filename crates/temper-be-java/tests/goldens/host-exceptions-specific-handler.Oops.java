package host_exceptions_specific_handler;

@SuppressWarnings("serial")
public final class Oops extends OopsException {
    public Oops() {}

    public String getMessage() {
        return "oops";
    }
}
