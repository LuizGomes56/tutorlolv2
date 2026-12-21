// Node, Deno and Bun read the wasm from disk at import, so the package is
// ready without calling `init`
import { readFileSync } from "node:fs";
import { initSync } from "./pkg/math_wasm.js";
import { loadMathError } from "./error.js";

initSync({ module: readFileSync(new URL("./pkg/math_wasm_bg.wasm", import.meta.url)) });
loadMathError();
