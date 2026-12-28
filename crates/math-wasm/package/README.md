# tutorlolv2-math

The Rust crate `math` compiled to WebAssembly with wasm-bindgen. Each file
mirrors a module of the crate:

| Rust                   | JavaScript                                      |
| ---------------------- | ----------------------------------------------- |
| `math::calculator`     | `import { calculator } from "tutorlolv2-math/calculator"` |
| `math::model`          | `import { OutputGame } from "tutorlolv2-math/model"`      |
| `math::realtime`       | `import { realtime } from "tutorlolv2-math/realtime"`     |
| `math::ChampionId`     | `import { ChampionId } from "tutorlolv2-math"`            |

The ids are classes too, with every method of their Rust type:
`Champion.of("Lux").abilities()` is `ChampionId::Lux.abilities()`. Inputs and
outputs hold ids as their names, as `"Lux"`, which `.id` gives back.

The root also exports every module, as `model.OutputGame`, and the types of
the plain objects that cross between JavaScript and Rust. An argument that
takes an id also takes its class: `view.item(Item.of("LudensEcho"))`.

## Loading

The package is an ES module and runs in any JavaScript environment:

- Node, Deno and Bun load the wasm at import: nothing to call
- Browsers and bundlers (Vite, webpack, esbuild) call `await init()` once
  before anything else. It fetches `pkg/math_wasm_bg.wasm`, or takes the
  module, bytes or URL given to it

`await init()` does nothing where the wasm is already loaded, so code that
runs everywhere can always call it.

## Builders

```ts
import { calculator, realtime } from "tutorlolv2-math";

using game = new calculator.Calculator(input)
    .with_combo(["Attack"])
    .with_monsters(true)
    .calculate();
using live = new realtime.RealtimeBuilder(frame)
    .with_combo([{ Ability: "Q" }])
    .with_purchases(true)
    .with_consume_components(true)
    .eval();
```

A result has only the damages against each enemy unless more is asked for, which
takes longer and makes the result larger:

- `dragons` of the calculator takes the soul of the player's team and the Aspect of the
  Dragon, as `{ ally: { soul: "Fire" }, aspect: 2100 }`, where `aspect` is the current game
  time in seconds. A live game tells both. Their damage is in `view.buffs()`.
- `active_player.hand_of_baron` of the calculator is the game time in seconds at which Baron
  Nashor was killed, and `void_grubs` how many the team killed, whose burn on turrets is
  `output.tower_burn`.
- `with_monsters(true)` adds the monsters to the calculator. Without it,
  `monster_view`, `monster_damages` and `monster_combo` are `undefined`
- `with_purchases(true)` adds to realtime the items the champion commonly builds,
  each as if it was bought: `siml_items`, `purchase_view`, `item_ranking`.
  `with_consume_components` only changes these

`with_known(known)` gives realtime what the game never says, instead of an
estimate. Every field is optional, and an enemy is found by its Riot ID:

```ts
using live = new realtime.RealtimeBuilder(frame)
    .with_known({
        stacks: 320, // of the player's champion
        enemies: [{ riot_id: "Name#TAG", health_ratio: 0.4, stacks: 700 }],
    })
    .eval();
```

A realtime frame is its text, its bytes (`Uint8Array`) or its parsed JSON.
Each `with_` method takes the builder and returns a new one, so the builder it
was called on can't be used again.

## Formulas

Each ability, item and rune formula is evaluated at a context, `Ctx`. Pass
only the fields it reads, the rest are zero but `level`, `1`, and
`crit_damage`, `175`, or a whole context, as `output.damages.ctx(r)` gives it:

```ts
Champion.of("Lux").eval("Q", { ability_power: 300, q_level: 5 });
Champion.eval_ability("Aatrox", "Q1Max", { attack_damage: 200, q_level: 3 });
Item.of("LudensEcho").eval({ ability_power: 300 }, "Ranged"); // [min, max]
ctx({ enemy_armor: 100 }); // the whole context, multipliers derived
```

The result is the raw formula, before resistances and modifiers. TypeScript
checks the ability of a champion it knows: `Champion.of("Kayn").eval("Q", {})`
is a type error, as Kayn has `QMin` and `QMax`. The other formulas of the
calculator, such as `tower_damage`, are in `model.formulas`.

## Formulas as text

The formulas as text come in a second build, `tutorlolv2-math/debug`, which
adds about 130 KB of wasm. It exports everything the default build does, with
`formula` on `Champion`, `Item` and `Rune`. Don't mix classes from both builds.

```ts
import { Champion, ctx_variables } from "tutorlolv2-math/debug";

const source = Champion.of("Akali").formula("Q");
// (() => { switch (ctx.map) { case "Arena": return 70 + 30 * (ctx.q_level - 1); … } })()
//     + 0.65 * ctx.attack_damage + …

Champion.of("Akali").formula("Q", { language: "Rust" }); // match map { … }, as the apps show it
Champion.of("Akali").formula("Q", { html: true }); // <span class="C4">switch</span> …
```

A formula in JavaScript is an expression over `ctx`, an object of every
variable, as `ctx_variables(ctx)` gives it. It calls the formulas it refers to
as `ludens_echo.melee_min(ctx)`, named as the generated Rust functions are. In a
`switch (true)`, the last case is also the `default`, as the Rust `match` it
comes from covers every value.

## Errors

Everything throws a `MathError`, an `Error` whose `kind` is a tagged union, so
errors are told apart without reading the message:

```ts
try {
    builder.calculate_with_combo();
} catch (error) {
    if (error instanceof MathError && "Combo" in error.kind) {
        console.log(error.kind.Combo); // { UnknownAbility: "Q8Max" }
    }
}
```

## Building

Needs the `wasm32-unknown-unknown` target and the `wasm-bindgen` CLI at the
version `crates/math/Cargo.toml` pins. wasm-opt comes from the `binaryen` dev
dependency:

```sh
npm install
npm run build   # both builds: cargo with the `wasm` profile, wasm-bindgen, then wasm-opt -O4
npm run build:release   # only `pkg/`, the default build
npm run build:debug     # only `pkg-debug/` and `debug/`, with `formula-docs`
```

Results and views are classes holding WebAssembly memory: free them with
`using`, or `free()`. A view keeps its result alive until both are freed.
