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
takes an id also takes its class: `output.monster_view(Monster.of("Gromp"))`.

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

using game = new calculator.Calculator(input).with_combo(["Attack"]).calculate();
using live = new realtime.RealtimeBuilder(frame)
    .with_combo([{ Ability: "Q" }])
    .with_consume_components(true)
    .eval();
```

A realtime frame is its text, its bytes (`Uint8Array`) or its parsed JSON.
Each `with_` method takes the builder and returns a new one, so the builder it
was called on can't be used again.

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
npm run build   # cargo with the `wasm` profile, wasm-bindgen, then wasm-opt -O4
```

Results and views are classes holding WebAssembly memory: free them with
`using`, or `free()`. A view keeps its result alive until both are freed.
