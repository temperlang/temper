# Net Response Not Found Functional Test

An HTTP error status is still a response. `send` resolves with it, and
`status` says what it was. The test server answers 404 at `/missing`.

    let { NetRequest, NetResponse } = import("std/net");

    let url = "http://127.0.0.1:${testServerPort}/missing";

    async { (): GeneratorResult<Empty> extends GeneratorFn =>
      let resp = await new NetRequest(url).send();
      if (resp == null) {
        console.log("no response");
      } else {
        console.log("status ${resp.status.toString()}");
        let body: String = (await resp.bodyContent) ?? "missing";
        console.log("body ${body}");
      }

When there is no response at all, because nothing listens on the port,
the promise resolves to null.

      let none = await new NetRequest("http://127.0.0.1:1/").send();
      console.log(if (none == null) { "no response from port 1" } else { "port 1 answered" });
    }

```log
status 404
body not here
no response from port 1
```
