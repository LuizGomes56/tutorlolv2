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
the plain objects that cross between JavaScript and Rust.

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
