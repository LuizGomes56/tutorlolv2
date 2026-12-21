// Mirrors `math::calculator`
import "#init";
import { calculator as bindings } from "./pkg/math_wasm.js";

export const { calculator, Calculator } = bindings;
