// Mirrors `math::realtime`
import { realtime as bindings } from "./pkg/math_wasm.js";

export declare const realtime: typeof bindings.realtime;
export declare const get_dragons: typeof bindings.get_dragons;

export declare const RealtimeBuilder: typeof bindings.RealtimeBuilder;
export type RealtimeBuilder = (typeof bindings.RealtimeBuilder)["prototype"];
