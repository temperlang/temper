package host_exceptions_a_panic_passes_a_generic_call_s_handler_of_several_libraries;

@SuppressWarnings("serial")
public final class Oops extends OopsException {
    public Oops() {}

    public String getMessage() {
        return "oops";
    }
}
