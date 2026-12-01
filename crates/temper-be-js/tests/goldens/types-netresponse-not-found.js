import {
  adaptAwaiter,
  netResponseGetBodyContent,
  netResponseGetStatus,
  runAsync,
} from "@temperlang/core";
import { NetRequest } from "@temperlang/std/net";

const url = `http://127.0.0.1:${28461}/missing`;

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn(doAwait) {
  const resp = yield doAwait(new NetRequest(url).send());
  if (resp == null) {
    console.log("no response");
  } else {
    console.log(`status ${netResponseGetStatus(resp)}`);
    const body = (yield doAwait(netResponseGetBodyContent(resp))) ?? "missing";
    console.log(`body ${body}`);
  }
  const none = yield doAwait(new NetRequest("http://127.0.0.1:1/").send());
  console.log(none == null ? "no response from port 1" : "port 1 answered");
}

runAsync(adaptAwaiter(fn));
