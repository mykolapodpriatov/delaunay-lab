import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const html = readFileSync(new URL("./index.html", import.meta.url), "utf8");
const main = readFileSync(new URL("./src/main.ts", import.meta.url), "utf8");
const draw = readFileSync(new URL("./src/draw.ts", import.meta.url), "utf8");

test("checkbox ids are the layer keys draw.ts reads", () => {
  const ids = [...html.matchAll(/id="(show-[a-z]+)"/g)].map((match) => match[1]);
  const keys = ids.map((id) => id.slice("show-".length));
  assert.deepEqual(keys, ["delaunay", "voronoi", "hull"]);

  for (const key of keys) {
    assert.match(main, new RegExp(`#show-${key}`));
    assert.match(main, new RegExp(`${key}:`));
    assert.match(draw, new RegExp(`layers\\.${key}`));
  }

  const readByDraw = [...draw.matchAll(/layers\.([a-z]+)/g)].map((match) => match[1]);
  assert.deepEqual([...readByDraw].sort(), [...keys].sort());
});
