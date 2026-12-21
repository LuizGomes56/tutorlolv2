// Runs against the packaged module: `cargo pack` copies the `.wasm` next to
// `index.js` and the golden fixtures of tutorlolv2-math into `test/fixtures`
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load } from "../index.js";

const fixture = async (name) =>
    readFile(new URL(`./fixtures/${name}`, import.meta.url), "utf8");

const engine = await load();

test("realtime takes the game payload as an object or as text", async () => {
    const input = await fixture("realtime.input.json");
    const expected = JSON.parse(await fixture("realtime.view.json"));

    assert.deepEqual(engine.realtime(JSON.parse(input)), expected);
    assert.deepEqual(engine.realtime(input), expected);
});

test("calculator gives what the Rust crate gives", async () => {
    const input = JSON.parse(await fixture("calculator.input.json"));

    assert.deepEqual(
        engine.calculator(input),
        JSON.parse(await fixture("calculator.view.json")),
    );
});

test("quick calls take a partial context", () => {
    const ctx = { level: 5, enemy_max_health: 4200 };
    const expected = (0.04 + (0.06 / 17) * 4) * 4200;

    assert.ok(Math.abs(engine.champions.aatrox.p(ctx) - expected) < 0.01);
    assert.equal(
        engine.champions.aatrox.p(ctx),
        engine.eval("Aatrox", "p", ctx),
    );
    assert.equal(typeof engine.champions.master_yi.qmin, "function");
});

test("items and runes give the minimum and maximum of an attack type", () => {
    const ctx = {
        level: 11,
        attack_damage: 180,
        enemy_current_health: 1500,
        enemy_max_health: 2400,
    };
    const melee = engine.items.blade_of_the_ruined_king(ctx);
    const ranged = engine.items.blade_of_the_ruined_king(ctx, "ranged");

    assert.equal(melee.min, engine.eval("BladeOfTheRuinedKing", "melee", ctx));
    assert.equal(
        ranged.min,
        engine.eval("BladeOfTheRuinedKing", "ranged", ctx),
    );
    assert.ok(melee.min > ranged.min, "the ranged formula is smaller");
    assert.ok(engine.runes.electrocute(ctx).min > 0);
});

test("errors throw with the engine's message, and the engine keeps working", () => {
    assert.throws(() => engine.eval("Nobody", "p", {}), /Nobody/);
    assert.throws(() => engine.realtime("{"), /line 1/);
    assert.ok(
        engine.champions.aatrox.p({ level: 1, enemy_max_health: 1000 }) > 0,
    );
});

test("version names the package and the game patch", () => {
    const { package: version, game_patch } = engine.version();

    assert.match(version, /^\d+\.\d+\.\d+$/);
    assert.match(game_patch, /^\d+\.\d+/);
});
