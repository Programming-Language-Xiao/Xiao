// Regenerate only the marked blocks. The checked-in module has no Node dependency.
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";

assert.equal(process.versions.unicode, "17.0", "Regeneration requires Unicode 17.0");
const file = new URL("../../stdlib/unicode.xiao", import.meta.url);
const source = readFileSync(file, "utf8");
const kinds = "Cn Lo Ll Lu Lt Lm Mn Mc Me Nd Nl No Pc Pd Ps Pe Pi Pf Po Sm Sc Sk So Zs Zl Zp Cc Cf Co".split(" ");
const categories = kinds.map(kind => new RegExp(`\\p{General_Category=${kind}}`, "u"));
const digits = "0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVW";

/** Encode a scalar as four ASCII digits safe inside Xiao string literals. */
function key(point) {
    let result = "";
    for (let i = 0; i < 4; ++i) {
        result = digits[point % 40] + result;
        point = Math.floor(point / 40);
    }
    assert.equal(point, 0);
    return result;
}

/** For casing, store only changed non-ASCII scalars. Space is never a case mapping. */
function record(rows, scalar, mapped) {
    if (scalar === mapped) return;
    const letters = [...mapped];
    assert(letters.length >= 1 && letters.length <= 3 && !/[\s"\\]/u.test(scalar + mapped));
    rows.push(scalar + mapped + " ".repeat(3 - letters.length));
}

const runs = [];
const ascii = [];
const lower = [];
const upper = [];
let last;
for (let point = 0; point <= 0x10ffff; ++point) {
    if (point >= 0xd800 && point <= 0xdfff) continue;
    const scalar = String.fromCodePoint(point);
    const kind = kinds[categories.findIndex(re => re.test(scalar))];
    assert(kind);
    if (kind !== last) runs.push(key(point) + kind);
    last = kind;
    if (point < 128) {
        ascii.push(kind);
        continue;
    }
    record(lower, scalar, scalar.toLowerCase());
    record(upper, scalar, scalar.toUpperCase());
}

/** Emit both directions from one loop without adding helper exports to the module. */
function mapping(name, rows, ascii, delta) {
    return `def ${name}(str text) -> str
    # Non-ASCII records: source scalar, then one to three outputs padded with spaces.
    mappings = "${rows.join("")}"
    chunks = []
    count = 0
    block = ""
    used = 0
    for character in text
        point = int(character)
        mapped = character
        if point < 128
            if point >= ${ascii} and point <= ${ascii + 25}
                mapped = chr(point ${delta})
        else
            low = 0
            high = ${rows.length}
            while low < high
                middle = (low + high) // 2
                offset = middle * 4
                key = int(mappings[offset])
                if key < point
                    low = middle + 1
                elif key > point
                    high = middle
                else
                    mapped = mappings[offset + 1]
                    if mappings[offset + 2] != " "
                        mapped = mapped + mappings[offset + 2]
                        if mappings[offset + 3] != " "
                            mapped = mapped + mappings[offset + 3]
                    break
        block = block + mapped
        used = used + 1
        if used == 64
            array_push(chunks, block)
            count = count + 1
            block = ""
            used = 0
    if count == 0
        return block
    if used > 0
        array_push(chunks, block)
        count = count + 1
    # Merge bounded blocks pairwise, following std.csv.
    while count > 1
        merged = []
        index = 0
        while index < count
            part = str(chunks[index])
            if index + 1 < count
                part = part + str(chunks[index + 1])
            array_push(merged, part)
            index = index + 2
        chunks = merged
        count = (count + 1) // 2
    return str(chunks[0])`;
}

/** Preserve hand-written code outside a unique, explicitly delimited block. */
function replaceBlock(module, name, code) {
    const start = `# generated: ${name}\n`;
    const end = `# end: ${name}`;
    assert.equal(module.split(start).length, 2);
    assert.equal(module.split(end).length, 2);
    const offset = module.indexOf(start) + start.length;
    const limit = module.indexOf(end);
    assert(offset <= limit);
    const indent = module.slice(module.lastIndexOf("\n", module.indexOf(start)) + 1, module.indexOf(start));
    return module.slice(0, offset) + code + "\n" + indent + module.slice(limit);
}

// Static source linking cannot release a branch-local owned string in LLVM.
const table = `    ascii = "${ascii.join("")}"
    if point < 128
        return ascii[point * 2] + ascii[point * 2 + 1]
    runs = "${runs.join("")}"
    high = ${runs.length}`;
const withRuns = replaceBlock(source, "categories", table);
const output = replaceBlock(withRuns, "case", [
    mapping("lower", lower, 65, "+ 32"),
    mapping("upper", upper, 97, "- 32"),
].join("\n\n"));
if (process.argv[2] === "--write") writeFileSync(file, output);
else assert(source === output, "Stale stdlib/unicode.xiao; regenerate with --write");
console.log(`Unicode ${process.versions.unicode}: ${runs.length} runs, ${lower.length} lower, ${upper.length} upper (non-ASCII)`);
