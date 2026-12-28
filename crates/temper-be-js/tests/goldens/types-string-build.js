import {
  stringBuilderAppendCodePoint,
  stringStep,
  type,
} from "@temperlang/core";

/**
 * @param {string[]} b
 * @param {string} s
 * @returns {string}
 */
function spaced(b, s) {
  b[0] += " ";
  return s;
}

class StringBuilderOwner extends /* @__PURE__ */ type() {
  /** @type {string[]} */
  #builder;

  /** @param {string[]} builder */
  constructor(builder) {
    super();
    this.#builder = builder;
  }

  /** @returns {string[]} */
  get builder() {
    return this.#builder;
  }
}

class Joiner extends /* @__PURE__ */ type() {
  /** @type {string[]} */
  #parts;
  /** @type {number} */
  #count;

  /** @param {string[]} parts */
  constructor(parts) {
    super();
    this.#parts = parts;
    this.#count = 0;
  }

  /** @returns {string[]} */
  get parts() {
    return this.#parts;
  }

  /**
   * @param {string} s
   * @returns {string}
   */
  #separated(s) {
    if (this.#count > 0) {
      this.#parts[0] += ", ";
    }
    this.#count = (this.#count + 1) | 0;
    return s;
  }

  /** @param {string} s */
  add(s) {
    const t$0 = this.#parts;
    const t$1 = this.#separated(s);
    t$0[0] += t$1;
  }
}

const builder = [""];
builder[0] += "Hi ";
stringBuilderAppendCodePoint(builder, 127759);
const source = "Wow!! Neato!";
const bangIndex = stringStep(source, 0, 3);
const spaceIndex = stringStep(source, bangIndex, 2);
builder[0] += source.substring(bangIndex, spaceIndex);
const built = builder[0];
builder[0] += "\n";
builder[0] += built;
console.log(builder[0]);
try {
  stringBuilderAppendCodePoint(builder, 1114112);
} catch {
  console.log("High code blocked.");
}
try {
  stringBuilderAppendCodePoint(builder, 55296);
} catch {
  console.log("Surrogate blocked.");
}
console.log(builder[0]);
builder[0] = "";
builder[0] += "Back to square zero.";
console.log(builder[0]);
builder[0] = "";
builder[0] += "a??=b??/c??>d???e";
const marks = builder[0];
console.log(marks);
console.log(`Same: ${marks === "a??=b??/c??>d???e"}`);
builder[0] = "";
builder[0] += "??";
try {
  stringBuilderAppendCodePoint(builder, 1);
} catch {
  console.log("No U+1.");
}
builder[0] += "0";
try {
  stringBuilderAppendCodePoint(builder, 8364);
} catch {
  console.log("No euro.");
}
builder[0] += "1";
console.log(`Digits after escapes: ${builder[0] === "??\x010€1"}`);
const owner = /* @__PURE__ */ new StringBuilderOwner([""]);
owner.builder[0] += "Hi from inside.";
console.log(owner.builder[0]);
builder[0] = "";
builder[0] += "a";
const t$2 = spaced(builder, "b");
builder[0] += t$2;
const cd = "cd";
const t$3 = spaced(builder, cd).substring(0, cd.length);
builder[0] += t$3;
console.log(`[${builder[0]}]`);
const joiner = /* @__PURE__ */ new Joiner([""]);
joiner.add("x");
joiner.add("y");
joiner.add("z");
console.log(`[${joiner.parts[0]}]`);
