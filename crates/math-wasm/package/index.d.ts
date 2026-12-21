// Mirrors the root of the crate `math`: the ids, every module, and the types.
// The modules are exported again from their own files, which name their classes
// as types too, as `model.OutputGame`
// wasm-bindgen declares how the wasm is loaded with the DOM types, which Node
// projects without the `dom` lib lack
/// <reference lib="dom" />
import type {
    AbilityId,
    ChampionAbilities,
    ChampionId,
    Ctx,
    CtxFields,
    CtxVar,
    InitInput,
    MathErrorKind,
} from "./pkg/math_wasm.js";
import type * as bindings from "./pkg/math_wasm.js";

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

/** A whole context, as `output.damages.ctx(r)` gives it, or some of its fields */
type CtxInput = Ctx | Partial<CtxFields>;

/**
 * A champion whose id TypeScript knows, so that `eval` takes only its abilities:
 * `Champion.of("Kayn").eval("Q", ctx)` is a type error, as Kayn has `QMin` and
 * `QMax`. The class is the one of wasm-bindgen, declared again with generics,
 * which it can't write
 */
export interface Champion<C extends ChampionId = ChampionId>
    extends Omit<bindings.Champion, "id" | "eval" | "identifiers"> {
    readonly id: C;
    /** The formula of `ability` at `ctx`: raw damage, before resistances and modifiers */
    eval(ability: ChampionAbilities[C], ctx: CtxInput): number;
    /** The fields of `Ctx` the formula of `ability` reads */
    identifiers(ability: ChampionAbilities[C]): CtxVar[];
}

export declare const Champion: Omit<typeof bindings.Champion, "of" | "eval_ability" | "prototype"> & {
    readonly prototype: Champion;
    /** Throws when `id` is not one */
    of<C extends ChampionId>(id: C): Champion<C>;
    /**
     * As `Champion.eval`, for a champion given as its id, its class or its name in
     * any language. An id or a typed class checks the ability, a name in another
     * language is checked when it runs
     */
    eval_ability<C extends ChampionId>(
        champion: Champion<C>,
        ability: ChampionAbilities[C],
        ctx: CtxInput,
    ): number;
    eval_ability<S extends string>(
        champion: S,
        ability: S extends ChampionId ? ChampionAbilities[S] : AbilityId,
        ctx: CtxInput,
    ): number;
};
