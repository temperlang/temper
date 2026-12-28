import { type } from "@temperlang/core";

/** @param {string} message */
function say(message) {
  console.log(message);
}

class Something extends /* @__PURE__ */ type() {
  /** @type {string} */
  #message;

  /** @param {string} message */
  constructor(message) {
    super();
    this.#message = message;
  }

  sayMessage() {
    say(this.#message);
  }
}

const something = /* @__PURE__ */ new Something("Hello, World!");
something.sayMessage();
