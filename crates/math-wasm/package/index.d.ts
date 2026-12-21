// Mirrors the root of the crate `math`: the ids, every module, and the types.
// The modules are exported again from their own files, which name their classes
// as types too, as `model.OutputGame`
// wasm-bindgen declares how the wasm is loaded with the DOM types, which Node
// projects without the `dom` lib lack
/// <reference lib="dom" />
import type {
    AbilityId,
    AttackType,
    ChampionAbilities,
    ChampionCtx,
    ChampionId,
    Ctx,
    CtxFields,
    CtxVar,
    FormulaOptions,
    InitInput,
    ItemCtx,
    ItemId,
    MathErrorKind,
    RuneCtx,
    RuneId,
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
 * A whole context, or the fields `K` a formula reads with any others. Missing
 * fields take their defaults
 */
export type CtxFor<K extends keyof CtxFields> = Ctx | (Pick<CtxFields, K> & Partial<CtxFields>);

/** The fields ability `A` of champion `C` reads, or none when `C` isn't known */
type ChampionFields<C extends ChampionId, A> = ChampionId extends C
    ? never
    : A extends keyof ChampionCtx[C]
      ? ChampionCtx[C][A] & keyof CtxFields
      : never;

/**
 * A champion whose id TypeScript knows, so that `eval` takes only its abilities
 * and asks for the fields each one reads: `Champion.of("Kayn").eval("Q", ctx)`
 * is a type error, as Kayn has `QMin` and `QMax`, and so is
 * `Champion.of("Lux").eval("Q", { ability_power: 300 })`, which lacks `q_level`.
 * The class is the one of wasm-bindgen, declared again with generics, which it
 * can't write
 */
export interface Champion<C extends ChampionId = ChampionId>
    extends Omit<bindings.Champion, "id" | "eval" | "identifiers" | "formula"> {
    readonly id: C;
    /** The formula of `ability` at `ctx`: raw damage, before resistances and modifiers */
    eval<A extends ChampionAbilities[C]>(ability: A, ctx: CtxFor<ChampionFields<C, A>>): number;
    /** The fields of `Ctx` the formula of `ability` reads */
    identifiers(ability: ChampionAbilities[C]): CtxVar[];
    // Uncommented in `debug/`, which has the formulas, by scripts/debug.js
    //debug: /** The formula of `ability` as text, in JavaScript unless `options` says otherwise */
    //debug: formula(ability: ChampionAbilities[C], options?: FormulaOptions): string;
}

export declare const Champion: Omit<typeof bindings.Champion, "of" | "eval_ability" | "prototype"> &
    Function & {
    readonly prototype: Champion;
    /** Throws when `id` is not one */
    of<C extends ChampionId>(id: C): Champion<C>;
    /**
     * As `Champion.eval`, for a champion given as its id, its class or its name in
     * any language. An id or a typed class checks the ability and its fields, a
     * name in another language is checked when it runs
     */
    eval_ability<C extends ChampionId, A extends ChampionAbilities[C]>(
        champion: Champion<C>,
        ability: A,
        ctx: CtxFor<ChampionFields<C, A>>,
    ): number;
    eval_ability<S extends string, A extends S extends ChampionId ? ChampionAbilities[S] : AbilityId>(
        champion: S,
        ability: A,
        ctx: S extends ChampionId ? CtxFor<ChampionFields<S, A>> : CtxInput,
    ): number;
};

/** An item whose id TypeScript knows, so that `eval` asks for the fields it reads */
export interface Item<I extends ItemId = ItemId> extends Omit<bindings.Item, "id" | "eval"> {
    readonly id: I;
    /** The `[minimum, maximum]` formulas at `ctx`: raw damage, before resistances and modifiers */
    eval(
        ctx: CtxFor<ItemId extends I ? never : ItemCtx[I] & keyof CtxFields>,
        attack_type: AttackType,
    ): [number, number];
}

export declare const Item: Omit<typeof bindings.Item, "of" | "prototype"> &
    Function & {
    readonly prototype: Item;
    /** Throws when `id` is not one */
    of<I extends ItemId>(id: I): Item<I>;
};

/** A rune whose id TypeScript knows, so that `eval` asks for the fields it reads */
export interface Rune<R extends RuneId = RuneId> extends Omit<bindings.Rune, "id" | "eval"> {
    readonly id: R;
    /** The `[minimum, maximum]` formulas at `ctx`: raw damage, before resistances and modifiers */
    eval(
        ctx: CtxFor<RuneId extends R ? never : RuneCtx[R] & keyof CtxFields>,
        attack_type: AttackType,
    ): [number, number];
}

export declare const Rune: Omit<typeof bindings.Rune, "of" | "prototype"> &
    Function & {
    readonly prototype: Rune;
    /** Throws when `id` is not one */
    of<R extends RuneId>(id: R): Rune<R>;
};
