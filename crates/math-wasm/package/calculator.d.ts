// Mirrors `math::calculator`
import { calculator as bindings } from "./pkg/math_wasm.js";

export declare const calculator: typeof bindings.calculator;

export declare const Calculator: typeof bindings.Calculator;
export type Calculator = (typeof bindings.Calculator)["prototype"];
