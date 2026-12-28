import { ExportedClass } from "./exporter.js";

const x = /* @__PURE__ */ new ExportedClass(42);
console.log(`foo = ${x.foo}`);
