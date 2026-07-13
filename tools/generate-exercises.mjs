import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..");
const catalogPath = path.join(root, "crates", "exercise-generator", "families.psv");
const outDir = path.resolve(process.argv[2] ?? path.join(root, "generated"));
const variants = Number(process.argv[3] ?? 192);

if (!Number.isInteger(variants) || variants < 1) {
  throw new Error("variants must be a positive integer");
}

const rows = fs.readFileSync(catalogPath, "utf8")
  .split(/\r?\n/)
  .filter((line) => line && !line.startsWith("#"))
  .map((line, index) => {
    const fields = line.split("|");
    if (fields.length !== 9) {
      throw new Error(`family line ${index + 2} has ${fields.length} fields, expected 9`);
    }
    const [code, slug, title, platform, scenario, expected, explanation, proof, trap] = fields;
    return { code, slug, title, platform, scenario, expected, explanation, proof, trap };
  });

if (rows.length !== 64) {
  throw new Error(`expected 64 exercise families, found ${rows.length}`);
}

const tasks = [
  "State the controlling rule and predict the result.",
  "Classify the behavior and identify the exact boundary value or trust check.",
  "Audit the scenario: name the broken invariant, attacker control and one invalidating fact.",
  "Design a minimal proof, a root-cause fix and a benign regression test.",
  "Give a production-grade analysis including runtime assumptions, maximum impact, likelihood and fix verification.",
];

const hints = [
  "Trace exact values, owners or identities; do not rely on a slogan.",
  "Test the first value/state on each side of the boundary.",
  "A pattern is not a finding until attacker control and reachability are shown.",
  "The exploit must fail after the fix while valid behavior still passes.",
  "Separate impact from likelihood and name the pinned runtime behavior you rely on.",
];

const clean = (value) => value.replace(/[\t\r\n]/g, " ");
const students = ["id\tfamily\tlevel\tplatform\tprompt\thint"];
const answers = ["id\texpected\texplanation\tproof_or_test\tcommon_trap"];

for (const family of rows) {
  for (let variant = 1; variant <= variants; variant += 1) {
    const level = ((variant - 1) % 5) + 1;
    const actor = 1 + ((variant * 17 + family.code.charCodeAt(0)) % 97);
    const amount = 1 + ((variant * 7919 + family.code.charCodeAt(1)) % 1_000_003);
    const boundary = (variant * variant + actor * 31) % 65_537;
    const id = `RWS-${family.code}-${String(variant).padStart(4, "0")}`;
    const prompt = `${family.scenario} Case parameters: actor=A${actor}; amount=${amount}; boundary=${boundary}; variant=${variant}. ${tasks[level - 1]}`;
    const expected = `${family.expected} Variant ${variant} must use the supplied case parameters.`;
    const explanation = `${family.explanation} Family: ${family.title} (${family.slug}).`;
    students.push([id, family.slug, level, family.platform, clean(prompt), hints[level - 1]].join("\t"));
    answers.push([id, clean(expected), clean(explanation), clean(family.proof), clean(family.trap)].join("\t"));
  }
}

fs.mkdirSync(outDir, { recursive: true });
fs.writeFileSync(path.join(outDir, "exercises.tsv"), `${students.join("\n")}\n`);
fs.writeFileSync(path.join(outDir, "answer-key.tsv"), `${answers.join("\n")}\n`);
process.stdout.write(`generated ${rows.length * variants} exercises in ${outDir}\n`);

