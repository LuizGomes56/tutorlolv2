// `MathError` is defined in the JavaScript wasm-bindgen generates for the Rust
// crate, so it is read from the wasm once it is loaded. It is a live binding:
// `undefined` until then
import { mathErrorClass } from "./pkg/math_wasm.js";

export let MathError;

export function loadMathError() {
    MathError ??= mathErrorClass();
}
