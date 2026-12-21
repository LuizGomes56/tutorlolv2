// Mirrors the root of the crate `math`: the ids, every module, and the types.
// The modules are exported again from their own files, which name their classes
// as types too, as `model.OutputGame`
// wasm-bindgen declares how the wasm is loaded with the DOM types, which Node
// projects without the `dom` lib lack
/// <reference lib="dom" />
import type { InitInput, MathErrorKind } from "./pkg/math_wasm.js";

export * from "./pkg/math_wasm.js";
export * as calculator from "./calculator.js";
export * as model from "./model.js";
export * as realtime from "./realtime.js";

/**
 * Loads the wasm. Browsers and bundlers await it once before any other call.
 * Node, Deno and Bun load it at import, where awaiting it does nothing
 */
export declare function init(input?: InitInput | Promise<InitInput>): Promise<void>;

/** Thrown by every function of this package. `kind` tells errors apart */
export declare class MathError extends Error {
    readonly name: "MathError";
    readonly kind: MathErrorKind;
}
