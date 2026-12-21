// Mirrors `math::realtime`
import "#init";
import { realtime as bindings } from "./pkg/math_wasm.js";

export const { realtime, get_dragons, RealtimeBuilder } = bindings;
