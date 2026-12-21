// Mirrors the classes of `math::model`. wasm-bindgen declares each class
// without exporting it, so each is named here both as a value and as the type
// of its instances. The plain objects `to_json` returns are the types of the
// same names at the root of the package
import { model as bindings } from "./pkg/math_wasm.js";

export declare const OutputGame: typeof bindings.OutputGame;
export type OutputGame = (typeof bindings.OutputGame)["prototype"];

export declare const Realtime: typeof bindings.Realtime;
export type Realtime = (typeof bindings.Realtime)["prototype"];

export declare const DamageView: typeof bindings.DamageView;
export type DamageView = (typeof bindings.DamageView)["prototype"];

export declare const ComboView: typeof bindings.ComboView;
export type ComboView = (typeof bindings.ComboView)["prototype"];

export declare const DamageTable: typeof bindings.DamageTable;
export type DamageTable = (typeof bindings.DamageTable)["prototype"];

/** Mirrors `math::model::formulas` */
export declare const formulas: typeof bindings.formulas;
