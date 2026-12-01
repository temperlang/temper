package netresponse_not_found;

import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.Nullable;
import temper.core.net.NetResponse;
import temper.std.net.NetRequest;

public final class NetresponseNotFoundGlobal {
    private NetresponseNotFoundGlobal() {}

    static final Console console;
    static final String url;

    static {
        console = Core.getConsole(Logger.getLogger("netresponse_not_found"));
        url = "http://127.0.0.1:" + 28461 + "/missing";
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class RespCell {
                @Nullable NetResponse value;
            }
            final RespCell resp = new RespCell();
            resp.value = null;
            class BodyCell {
                String value;
            }
            final BodyCell body = new BodyCell();
            body.value = "";
            class SubjectCell {
                @Nullable String value;
            }
            final SubjectCell subject = new SubjectCell();
            subject.value = null;
            class NoneCell {
                @Nullable NetResponse value;
            }
            final NoneCell none = new NoneCell();
            none.value = null;
            class AwaitedCell {
                @Nullable CompletableFuture<@Nullable NetResponse> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            awaited.value = null;
            class Awaited2Cell {
                @Nullable CompletableFuture<@Nullable String> value;
            }
            final Awaited2Cell awaited2 = new Awaited2Cell();
            awaited2.value = null;
            class Awaited3Cell {
                @Nullable CompletableFuture<@Nullable NetResponse> value;
            }
            final Awaited3Cell awaited3 = new Awaited3Cell();
            awaited3.value = null;
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            awaited.value = new NetRequest(url).send();
                            caseIndex.value = 1;
                            Core.awakeUpon(awaited.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 1:
                            resp.value = Core.getPromiseResult(awaited.value);
                            if (resp.value == null) {
                                caseIndex.value = 2;
                            } else {
                                caseIndex.value = 4;
                            }
                            break;
                        case 2:
                            console.log("no response");
                            caseIndex.value = 3;
                            break;
                        case 3:
                            awaited3.value = new NetRequest("http://127.0.0.1:1/").send();
                            caseIndex.value = 6;
                            Core.awakeUpon(awaited3.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 4:
                            console.log("status " + resp.value.getStatus());
                            awaited2.value = resp.value.getBodyContent();
                            caseIndex.value = 5;
                            Core.awakeUpon(awaited2.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 5:
                            subject.value = Core.getPromiseResult(awaited2.value);
                            body.value = subject.value == null ? "missing" : subject.value;
                            console.log("body " + body.value);
                            caseIndex.value = 3;
                            break;
                        case 6:
                            none.value = Core.getPromiseResult(awaited3.value);
                            console.log(none.value == null ? "no response from port 1" : "port 1 answered");
                            return DoneResult.get();
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
    }
}
