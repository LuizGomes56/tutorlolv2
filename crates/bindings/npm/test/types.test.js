// Type-checks the declarations against what the module really reads and writes:
// the golden fixtures of tutorlolv2-math, and calls as a user writes them.
// Needs the `typescript` dev dependency (`npm install`)
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";

const index = fileURLToPath(new URL("../index.js", import.meta.url));
const fixture = (name) =>
    readFileSync(new URL(`./fixtures/${name}`, import.meta.url), "utf8");

/** Diagnostics of `source`, a module that can import the package's types */
const diagnostics = (source) => {
    const file = join(
        mkdtempSync(join(tmpdir(), "tutorlolv2-types-")),
        "check.mts",
    );
    writeFileSync(
        file,
        `import type * as M from ${JSON.stringify(index)};\n${source}`,
    );

    const program = ts.createProgram([file], {
        strict: true,
        noEmit: true,
        target: ts.ScriptTarget.ES2022,
        module: ts.ModuleKind.NodeNext,
        moduleResolution: ts.ModuleResolutionKind.NodeNext,
    });

    return ts
        .getPreEmitDiagnostics(program)
        .map((d) => ts.flattenDiagnosticMessageText(d.messageText, "\n"));
};

// Checks a JSON value against `T` keeping its string literals, the ids, and
// without rejecting fields the type leaves out, as the game's payload has
const goldens = [
    ["realtime.input.json", "M.RiotRealtime"],
    ["realtime.view.json", "M.RealtimeView"],
    ["calculator.input.json", "M.OwnedInputGame"],
    ["calculator.view.json", "M.OutputGameView"],
];
const check = (json) =>
    "const check = <T,>() => <U extends T>(value: U) => value;\n" +
    goldens
        .map(
            ([name, ty], i) =>
                `export const v${i} = check<${ty}>()(${json(name)});`,
        )
        .join("\n");

test("the engine's real inputs and outputs have the declared types", () => {
    assert.deepEqual(diagnostics(check(fixture)), []);
});

test("an unknown champion does not type-check", () => {
    const renamed = (name) =>
        fixture(name).replace(
            /"champion_id":\s*"\w+"/,
            '"champion_id": "Nobody"',
        );
    const errors = diagnostics(check(renamed));

    assert.ok(
        errors.some((e) => e.includes('"Nobody"') && e.includes("ChampionId")),
        errors.join("\n"),
    );
});

test("calls type-check as a user writes them", () => {
    const errors = diagnostics(`
    declare const engine: M.Engine;
    const q: number = engine.champions.aatrox.q1min({ level: 5, ability_levels: { q: 3 } });
    const botrk: { min: number; max: number } = engine.items.blade_of_the_ruined_king({}, "ranged");
    const live: M.RealtimeView = engine.realtime("{}");
    const game: M.OutputGameView = engine.calculator(new Uint8Array());
    const ids: M.ChampionId[] = live.enemies.map((enemy) => enemy.champion_id);
    // @ts-expect-error not a champion, item or rune
    engine.eval("Nobody", "q", {});
    // @ts-expect-error a context field is a number
    engine.champions.aatrox.q1min({ level: "5" });
  `);

    assert.deepEqual(errors, []);
});

test("combos accept only what the champion's combo can list", () => {
  const game = (champion, combo) => `engine.calculator({
      active_player: {
        runes: [], rune_exceptions: [], abilities: { q: 5, w: 5, e: 5, r: 3 }, current_health: 0,
        data: { stats: null, items: [], item_exceptions: [], stacks: 0, level: 18, champion_id: "${champion}", is_mega_gnar: false },
      },
      enemy_players: [],
      dragons: { ally_fire_dragons: 0, ally_earth_dragons: 0, ally_chemtech_dragons: 0, enemy_earth_dragons: 0 },
      game_map: "SummonersRift",
      combo: ${combo},
    });`;
  const errors = (source) => diagnostics(`declare const engine: M.Engine;\n${source}`);

  // The champion is inferred from the input
  assert.deepEqual(errors(game("Aatrox", '["Attack", { Ability: "q1min" }, { Item: "LichBane" }, { Rune: "Electrocute" }]')), []);
  assert.ok(errors(game("Jinx", '[{ Ability: "q1min" }]')).some((e) => e.includes('"q1min"')));
  // Every-hit effects apply on every attack and are never listed
  assert.ok(errors(game("Aatrox", '[{ Item: "BladeOfTheRuinedKing" }]')).some((e) => e.includes("BladeOfTheRuinedKing")));
  // A live game's champion is known only when the caller names it
  assert.deepEqual(errors(`declare const frame: M.RiotRealtime;
    engine.realtime({ frame, combo: [{ Ability: "q1min" }] });
    engine.realtime<"Jinx">({ frame, combo: [{ Ability: "w" }] });`), []);
  assert.ok(errors(`declare const frame: M.RiotRealtime;
    engine.realtime<"Jinx">({ frame, combo: [{ Ability: "q1min" }] });`).length > 0);
});
