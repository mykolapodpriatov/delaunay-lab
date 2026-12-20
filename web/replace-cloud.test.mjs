import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const main = readFileSync(new URL("./src/main.ts", import.meta.url), "utf8");
const delaunay = readFileSync(new URL("./src/delaunay.ts", import.meta.url), "utf8");

function generateFromSource(source) {
  const marker = "export function generate";
  const start = source.indexOf(marker);
  const open = source.indexOf("{", start);
  let depth = 0;
  let end = -1;
  for (let i = open; i < source.length; i += 1) {
    if (source[i] === "{") depth += 1;
    else if (source[i] === "}") {
      depth -= 1;
      if (depth === 0) {
        end = i;
        break;
      }
    }
  }
  assert.ok(end > open, "generate() body was not found");
  return new Function("kind", "n", "w", "h", "seed", source.slice(open + 1, end));
}

const generate = generateFromSource(delaunay);

test("generate returns a fresh list and does not read the current sites", () => {
  const signature = delaunay.slice(
    delaunay.indexOf("export function generate"),
    delaunay.indexOf("{", delaunay.indexOf("export function generate")),
  );
  assert.equal(signature.includes("points"), false);

  const first = generate("uniform", 8, 100, 80, 5);
  const again = generate("uniform", 8, 100, 80, 5);
  assert.deepEqual(again, first);
  assert.equal(first.length, 8);
  assert.notDeepEqual(generate("uniform", 8, 100, 80, 6), first);

  const circle = generate("circle", 6, 200, 100, 1);
  assert.equal(circle.length, 6);
});

test("the generate buttons replace the site list", () => {
  const handler = main.slice(main.indexOf("[data-gen]"), main.indexOf('"#clear"'));
  assert.match(handler, /points = generate\(/);
  assert.doesNotMatch(handler, /points\.push|points\.concat|\[\.\.\.points/);
});
