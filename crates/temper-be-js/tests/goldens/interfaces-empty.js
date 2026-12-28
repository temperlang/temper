import { requireInstanceOf, type } from "@temperlang/core";

class Greeter extends /* @__PURE__ */ type() {}

class HiGreeter extends /* @__PURE__ */ type(Greeter) {
  greet() {
    console.log("Hi!");
  }
}

const greeter = /* @__PURE__ */ new HiGreeter();
requireInstanceOf(greeter, HiGreeter).greet();
