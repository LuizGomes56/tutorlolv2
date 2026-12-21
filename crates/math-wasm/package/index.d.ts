// Mirrors the root of the crate `math`: the ids, every module, and the types.
// The modules are exported again from their own files, which name their classes
// as types too, as `model.OutputGame`
export * from "./pkg/math_wasm.js";
export * as calculator from "./calculator.js";
export * as model from "./model.js";
export * as realtime from "./realtime.js";
