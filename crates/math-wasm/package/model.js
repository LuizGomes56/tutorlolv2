// Mirrors `math::model`
import "#init";
import { model as bindings } from "./pkg/math_wasm.js";

export const { OutputGame, Realtime, DamageView, ComboView, DamageTable, formulas } = bindings;
