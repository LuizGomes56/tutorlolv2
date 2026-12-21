// tutorlolv2-math for JavaScript: the Rust engine compiled to WebAssembly.
// Every call sends JSON to the module and reads JSON back, see crates/bindings

const WASM = new URL("./tutorlolv2_math.wasm", import.meta.url);
const encoder = new TextEncoder();
const decoder = new TextDecoder();

/**
 * Compiles the module. `source` is the `.wasm` as bytes, a `Response` or a URL;
 * without it the file next to this one is read (Node) or fetched (browsers).
 */
export async function load(source) {
    return new Engine(await compile(source ?? (await defaultSource())));
}

async function defaultSource() {
    if (globalThis.process?.versions?.node) {
        const { readFile } = await import("node:fs/promises");
        return readFile(WASM);
    }

    return fetch(WASM);
}

async function compile(source) {
    if (source instanceof URL || typeof source === "string") {
        source = fetch(source);
    }

    if (source instanceof Promise || source instanceof Response) {
        return WebAssembly.compileStreaming(source);
    }

    return WebAssembly.compile(source);
}

/** An instance of the engine, with the quick calls of every formula */
export class Engine {
    #module;
    #exports;

    constructor(module) {
        this.#module = module;
        this.#instantiate();

        const catalog = this.#call("catalog");

        this.champions = {};
        this.items = {};
        this.runes = {};

        for (const [module, { id, formulas }] of Object.entries(
            catalog.champions,
        )) {
            const champion = (this.champions[module] = {});

            for (const name of formulas) {
                champion[name] = (ctx) => this.eval(id, name, ctx);
            }
        }

        for (const kind of ["items", "runes"]) {
            for (const [module, id] of Object.entries(catalog[kind])) {
                this[kind][module] = (ctx, attack = "melee") => ({
                    min: this.eval(id, attack, ctx),
                    max: this.eval(id, `${attack}_max`, ctx),
                });
            }
        }
    }

    #instantiate() {
        this.#exports = new WebAssembly.Instance(this.#module, {}).exports;
    }

    /** Calls an export with `input` (JSON text or bytes) and parses its reply */
    #call(name, input) {
        const exports = this.#exports;
        let packed;

        try {
            if (input === undefined) {
                packed = exports[name]();
            } else {
                const bytes =
                    typeof input === "string" ? encoder.encode(input) : input;
                const ptr = exports.alloc(bytes.length);

                new Uint8Array(exports.memory.buffer, ptr, bytes.length).set(
                    bytes,
                );
                // The call takes the input and frees it
                packed = exports[name](ptr, bytes.length);
            }
        } catch (error) {
            // A trap leaves the instance unusable: start over with a new one
            this.#instantiate();
            throw new Error(
                `tutorlolv2-math: ${name} failed: ${error.message}`,
                { cause: error },
            );
        }

        const ptr = Number(BigInt.asUintN(64, packed) >> 32n);
        const len = Number(BigInt.asUintN(32, packed));
        const text = decoder.decode(
            new Uint8Array(exports.memory.buffer, ptr, len),
        );

        exports.dealloc(ptr, len);

        const reply = JSON.parse(text);

        if ("error" in reply) {
            throw new Error(reply.error);
        }

        return reply.ok;
    }

    /** Damage of every ability, item and rune in a live game, from the payload of
     * `https://127.0.0.1:2999/liveclientdata/allgamedata` (object, text or bytes),
     * or `{ frame, combo, consume_components, candidates }` */
    realtime(game) {
        return this.#call("realtime", json(game));
    }

    /** Damage of every ability, item and rune in a game you describe */
    calculator(input) {
        return this.#call("calculator", json(input));
    }

    /** One formula, as `eval("Aatrox", "q1min", ctx)` */
    eval(entity, name, ctx = {}) {
        return this.#call("eval", JSON.stringify({ entity, name, ctx }));
    }

    /** `{ package, game_patch }` */
    version() {
        return this.#call("version");
    }
}

/** Text and bytes go as they are, anything else as JSON */
function json(value) {
    return typeof value === "string" || value instanceof Uint8Array
        ? value
        : JSON.stringify(value);
}
