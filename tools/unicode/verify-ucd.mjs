// Check the committed data independently of the generator, ICU and Rust.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const root = process.argv[2];
assert(root && process.argv.length === 3, "Usage: node tools/unicode/verify-ucd.mjs <ucd-dir>|--fetch");
const source = readFileSync(new URL("../../stdlib/unicode.xiao", import.meta.url), "utf8");

async function rows(file, sha256) {
    let bytes;
    if (root === "--fetch") {
        const response = await fetch(`https://www.unicode.org/Public/17.0.0/ucd/${file}`, {
            signal: AbortSignal.timeout(60000),
        });
        assert(response.ok, `${file}: HTTP ${response.status}`);
        bytes = Buffer.from(await response.arrayBuffer());
    } else {
        bytes = readFileSync(join(root, file));
    }
    assert.equal(createHash("sha256").update(bytes).digest("hex"), sha256, file);
    return bytes.toString("utf8").split("\n").map(line => line.split("#", 1)[0].trim())
        .filter(Boolean).map(line => line.split(";").map(field => field.trim()));
}

const hex = value => Number.parseInt(value, 16);
function fill(table, range, value) {
    const [first, last = first] = range.split("..").map(hex);
    table.fill(value, first, last + 1);
}

const categories = new Array(0x110000);
const spaces = new Uint8Array(categories.length);
for (const [range, gc] of await rows("extracted/DerivedGeneralCategory.txt", "d62e5bab70ca74f099343f71224fa051cb1fdd61a1ab45c0488c44cfc0b6102e")) {
    fill(categories, range, gc);
}
for (const [range, prop] of await rows("PropList.txt", "130dcddcaadaf071008bdfce1e7743e04fdfbc910886f017d9f9ac931d8c64dd")) {
    if (prop === "White_Space") fill(spaces, range, 1);
}

// Unconditional SpecialCasing overrides the simple mappings, including identity overrides.
const lower = new Map();
const upper = new Map();
for (const fields of await rows("UnicodeData.txt", "2e1efc1dcb59c575eedf5ccae60f95229f706ee6d031835247d843c11d96470c")) {
    if (fields[13]) lower.set(hex(fields[0]), String.fromCodePoint(hex(fields[13])));
    if (fields[12]) upper.set(hex(fields[0]), String.fromCodePoint(hex(fields[12])));
}
for (const [key, small, , capital, condition] of await rows("SpecialCasing.txt", "efc25faf19de21b92c1194c111c932e03d2a5eaf18194e33f1156e96de4c9588")) {
    if (condition) continue;
    lower.set(hex(key), String.fromCodePoint(...small.split(" ").map(hex)));
    upper.set(hex(key), String.fromCodePoint(...capital.split(" ").map(hex)));
}

const ascii = source.match(/^ +ascii = "(.*)"$/m)[1];
const runs = source.match(/^ +runs = "(.*)"$/m)[1];
assert.equal(ascii.length, 256);
let offset = 0;
let previous;
const expected = ["", ""];
let count = 0;
for (let point = 0; point <= 0x10ffff; ++point) {
    if (point >= 0xd800 && point <= 0xdfff) continue;
    const gc = categories[point];
    if (point < 128) assert.equal(ascii.slice(point * 2, point * 2 + 2), gc);
    if (gc !== previous) {
        const key = runs.slice(offset, offset + 4);
        assert.match(key, /^[0-W]{4}$/);
        assert.equal([...key].reduce((n, c) => n * 40 + c.charCodeAt(0) - 48, 0), point);
        assert.equal(runs.slice(offset + 4, offset + 6), gc);
        previous = gc;
        offset += 6;
    }
    const space = gc[0] === "Z" || (gc === "Cc" && ((point >= 9 && point <= 13) || point === 133));
    assert.equal(space, Boolean(spaces[point]), `White_Space at ${point}`);
    if (point >= 128) {
        const c = String.fromCodePoint(point);
        for (const [i, mapped] of [lower.get(point), upper.get(point)].entries()) {
            if (mapped && mapped !== c) expected[i] += c + mapped + " ".repeat(3 - [...mapped].length);
        }
    }
    ++count;
}
assert.equal(offset, runs.length);
const tables = [...source.matchAll(/^ +mappings = "(.*)"$/gm)].map(match => match[1]);
assert.deepEqual(tables, expected);
console.log(`UCD 17.0.0: ${count} scalars, ${offset / 6} runs, ${spaces.reduce((a, b) => a + b)} White_Space, both non-ASCII mappings match`);
