package async_jumps;

import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.Supplier;
import temper.core.Core;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.LateInit;

final class Meter {
    private final String name;
    public int total;

    public Meter(String name) {
        this.name = name;
        this.total = 0;
    }

    public void add(int n) {
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class GotCell {
                int value;
            }
            final GotCell got = new GotCell();
            got.value = 0;
            class AwaitedCell {
                @LateInit CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            try {
                                awaited.value = AsyncJumpsGlobal.soon(n);
                                caseIndex.value = 3;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 1:
                            got.value = 0;
                            caseIndex.value = 2;
                            break;
                        case 2:
                            this.total = this.total + got.value;
                            AsyncJumpsGlobal.console.log(this.name + " " + this.total);
                            return DoneResult.get();
                        case 3:
                            try {
                                got.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 2;
                            } catch (RuntimeException ignored2) {
                                caseIndex.value = 1;
                            }
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
    }

    public int getTotal() {
        return this.total;
    }

    public void setTotal(int newTotal) {
        this.total = newTotal;
    }
}
