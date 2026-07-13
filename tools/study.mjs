import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const requestedFamily = process.argv[2];
const requestedLevel = process.argv[3] ? Number(process.argv[3]) : undefined;
const count = process.argv[4] ? Number(process.argv[4]) : 10;
const lines = fs.readFileSync(path.join(root, "generated", "exercises.tsv"), "utf8").trim().split(/\r?\n/);
const headers = lines.shift().split("\t");
let rows = lines.map((line) => Object.fromEntries(line.split("\t").map((value, i) => [headers[i], value])));

if (requestedFamily) rows = rows.filter((row) => row.family === requestedFamily);
if (requestedLevel) rows = rows.filter((row) => Number(row.level) === requestedLevel);
if (!rows.length) throw new Error("no exercises match the requested family/level");

for (let i = rows.length - 1; i > 0; i -= 1) {
  const j = Math.floor(Math.random() * (i + 1));
  [rows[i], rows[j]] = [rows[j], rows[i]];
}

for (const row of rows.slice(0, count)) {
  process.stdout.write(`\n${row.id} | ${row.family} | level ${row.level} | ${row.platform}\n${row.prompt}\nHint: ${row.hint}\n`);
}

