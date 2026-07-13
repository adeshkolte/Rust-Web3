import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..");
const failures = [];
const check = (condition, message) => { if (!condition) failures.push(message); };

function parseTsv(file, columns) {
  const lines = fs.readFileSync(file, "utf8").trimEnd().split(/\r?\n/);
  check(lines[0] === columns.join("\t"), `${path.basename(file)} header mismatch`);
  return lines.slice(1).map((line, index) => {
    const fields = line.split("\t");
    check(fields.length === columns.length, `${path.basename(file)} line ${index + 2} has ${fields.length} fields`);
    return Object.fromEntries(columns.map((column, i) => [column, fields[i] ?? ""]));
  });
}

const studentPath = path.join(root, "generated", "exercises.tsv");
const answerPath = path.join(root, "generated", "answer-key.tsv");
check(fs.existsSync(studentPath), "generated/exercises.tsv is missing");
check(fs.existsSync(answerPath), "generated/answer-key.tsv is missing");

let students = [];
let answers = [];
if (fs.existsSync(studentPath) && fs.existsSync(answerPath)) {
  students = parseTsv(studentPath, ["id", "family", "level", "platform", "prompt", "hint"]);
  answers = parseTsv(answerPath, ["id", "expected", "explanation", "proof_or_test", "common_trap"]);
}

check(students.length === 12_288, `expected 12,288 exercises, found ${students.length}`);
check(answers.length === students.length, `answer count ${answers.length} differs from exercise count ${students.length}`);
check(students.length >= 10_000, "exercise bank is below 10,000");

const studentIds = new Set();
const answerIds = new Set();
const families = new Map();
for (const row of students) {
  check(/^RWS-\d{2}-\d{4}$/.test(row.id), `invalid exercise id ${row.id}`);
  check(!studentIds.has(row.id), `duplicate exercise id ${row.id}`);
  studentIds.add(row.id);
  check(Number(row.level) >= 1 && Number(row.level) <= 5, `invalid level for ${row.id}`);
  check(Object.values(row).every(Boolean), `empty student field for ${row.id}`);
  check(!/common_trap|proof_or_test|expected answer/i.test(row.prompt), `answer marker leaked into ${row.id}`);
  families.set(row.family, (families.get(row.family) ?? 0) + 1);
}
for (const row of answers) {
  check(!answerIds.has(row.id), `duplicate answer id ${row.id}`);
  answerIds.add(row.id);
  check(Object.values(row).every(Boolean), `empty answer field for ${row.id}`);
}
check(families.size === 64, `expected 64 families, found ${families.size}`);
for (const [family, count] of families) check(count === 192, `${family} has ${count} variants, expected 192`);
for (const id of studentIds) check(answerIds.has(id), `missing answer for ${id}`);
for (const id of answerIds) check(studentIds.has(id), `orphan answer for ${id}`);

const labFiles = [
  "arithmetic.rs",
  "authorization.rs",
  "state_machines.rs",
  "platform_models.rs",
  "resource_and_serialization.rs",
].map((name) => path.join(root, "crates", "audit-labs", "src", name));
const labText = labFiles.map((file) => fs.readFileSync(file, "utf8")).join("\n");
const labNumbers = [...labText.matchAll(/fn lab_(\d{2})_/g)].map((match) => Number(match[1]));
const uniqueLabs = new Set(labNumbers);
check(uniqueLabs.size === 32, `expected 32 numbered lab tests, found ${uniqueLabs.size}`);
for (let i = 1; i <= 32; i += 1) check(uniqueLabs.has(i), `missing lab ${String(i).padStart(2, "0")}`);

const markdownFiles = fs.readdirSync(path.join(root, "book"))
  .filter((name) => name.endsWith(".md"))
  .map((name) => path.join(root, "book", name));
check(markdownFiles.length === 10, `expected 10 book chapters, found ${markdownFiles.length}`);
for (const file of markdownFiles) {
  const text = fs.readFileSync(file, "utf8");
  check(text.startsWith("# "), `${path.basename(file)} has no H1 title`);
  check(text.length > 1_000, `${path.basename(file)} is unexpectedly short`);
}

const readme = fs.readFileSync(path.join(root, "README.md"), "utf8");
for (const match of readme.matchAll(/\[[^\]]+\]\(([^)]+)\)/g)) {
  const target = match[1];
  if (!target.startsWith("http")) check(fs.existsSync(path.resolve(root, target)), `README link is broken: ${target}`);
}

if (failures.length) {
  process.stderr.write(`course validation failed (${failures.length}):\n- ${failures.join("\n- ")}\n`);
  process.exit(1);
}

process.stdout.write(`course validation passed: ${students.length} exercises, ${families.size} families, ${uniqueLabs.size} labs, ${markdownFiles.length} chapters\n`);

