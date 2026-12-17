package flat_options;

import temper.core.Nullable;

@FunctionalInterface
interface EitherInt {
    @Nullable Integer apply(@Nullable Integer a, @Nullable Integer b);
}
