// Mirrors the root of the crate `math`: the ids, every module, and the types
import "#init";
import initWasm from "./pkg/math_wasm.js";
import { loadMathError } from "./error.js";

export * from "./pkg/math_wasm.js";
export { MathError } from "./error.js";
export * as calculator from "./calculator.js";
export * as model from "./model.js";
export * as realtime from "./realtime.js";

export async function init(input) {
    await initWasm(input === undefined ? undefined : { module_or_path: input });
    loadMathError();
}
