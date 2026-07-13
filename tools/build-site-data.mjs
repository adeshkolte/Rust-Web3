import fs from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const outputDirectory = path.join(root, "public", "data", "exercises");

function parseTsv(source) {
  const lines = source.trim().split(/\r?\n/);
  const headers = lines.shift().split("\t");
  return lines.map((line) => {
    const values = line.split("\t");
    return Object.fromEntries(headers.map((header, index) => [header, values[index] ?? ""]));
  });
}

const [exerciseSource, answerSource] = await Promise.all([
  fs.readFile(path.join(root, "generated", "exercises.tsv"), "utf8"),
  fs.readFile(path.join(root, "generated", "answer-key.tsv"), "utf8"),
]);

const answers = new Map(parseTsv(answerSource).map((answer) => [answer.id, answer]));
const families = new Map();

for (const exercise of parseTsv(exerciseSource)) {
  const answer = answers.get(exercise.id);
  if (!answer) throw new Error(`missing answer for ${exercise.id}`);
  const entry = {
    id: exercise.id,
    family: exercise.family,
    level: Number(exercise.level),
    platform: exercise.platform,
    prompt: exercise.prompt,
    hint: exercise.hint,
    expected: answer.expected,
    explanation: answer.explanation,
    proofOrTest: answer.proof_or_test,
    commonTrap: answer.common_trap,
  };
  const group = families.get(exercise.family) ?? [];
  group.push(entry);
  families.set(exercise.family, group);
}

await fs.rm(outputDirectory, { recursive: true, force: true });
await fs.mkdir(outputDirectory, { recursive: true });

const manifest = [];
for (const [family, exercises] of [...families.entries()].sort(([a], [b]) => a.localeCompare(b))) {
  const file = `${family}.json`;
  manifest.push({
    family,
    file,
    count: exercises.length,
    levels: [...new Set(exercises.map((exercise) => exercise.level))].sort(),
    platforms: [...new Set(exercises.map((exercise) => exercise.platform))].sort(),
  });
  await fs.writeFile(path.join(outputDirectory, file), JSON.stringify(exercises));
}

await fs.writeFile(
  path.join(outputDirectory, "manifest.json"),
  JSON.stringify({ total: [...families.values()].reduce((sum, items) => sum + items.length, 0), families: manifest }),
);

process.stdout.write(`built ${manifest.length} exercise families for the website\n`);
