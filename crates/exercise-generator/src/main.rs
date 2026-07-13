#![forbid(unsafe_code)]

use std::env;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

const DEFAULT_VARIANTS: usize = 192;
const FAMILIES: &str = include_str!("../families.psv");

#[derive(Debug)]
struct Family<'a> {
    code: &'a str,
    slug: &'a str,
    title: &'a str,
    platform: &'a str,
    scenario: &'a str,
    expected: &'a str,
    explanation: &'a str,
    proof: &'a str,
    trap: &'a str,
}

fn parse_families() -> Result<Vec<Family<'static>>, String> {
    FAMILIES
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .enumerate()
        .map(|(index, line)| {
            let fields: Vec<&str> = line.split('|').collect();
            if fields.len() != 9 {
                return Err(format!(
                    "family line {} has {} fields, expected 9",
                    index + 2,
                    fields.len()
                ));
            }
            Ok(Family {
                code: fields[0],
                slug: fields[1],
                title: fields[2],
                platform: fields[3],
                scenario: fields[4],
                expected: fields[5],
                explanation: fields[6],
                proof: fields[7],
                trap: fields[8],
            })
        })
        .collect()
}

fn clean(value: &str) -> String {
    value.replace(['\t', '\n', '\r'], " ")
}

fn level_task(level: usize) -> &'static str {
    match level {
        1 => "State the controlling rule and predict the result.",
        2 => "Classify the behavior and identify the exact boundary value or trust check.",
        3 => {
            "Audit the scenario: name the broken invariant, attacker control and one invalidating fact."
        }
        4 => "Design a minimal proof, a root-cause fix and a benign regression test.",
        5 => {
            "Give a production-grade analysis including runtime assumptions, maximum impact, likelihood and fix verification."
        }
        _ => unreachable!("levels are generated from 1 through 5"),
    }
}

fn hint(level: usize) -> &'static str {
    match level {
        1 => "Trace exact values, owners or identities; do not rely on a slogan.",
        2 => "Test the first value/state on each side of the boundary.",
        3 => "A pattern is not a finding until attacker control and reachability are shown.",
        4 => "The exploit must fail after the fix while valid behavior still passes.",
        5 => "Separate impact from likelihood and name the pinned runtime behavior you rely on.",
        _ => unreachable!("levels are generated from 1 through 5"),
    }
}

fn write_bank(out_dir: &Path, variants: usize) -> Result<usize, Box<dyn std::error::Error>> {
    if variants == 0 {
        return Err("variants must be greater than zero".into());
    }
    let families = parse_families().map_err(io::Error::other)?;
    fs::create_dir_all(out_dir)?;
    let mut student = BufWriter::new(File::create(out_dir.join("exercises.tsv"))?);
    let mut answers = BufWriter::new(File::create(out_dir.join("answer-key.tsv"))?);
    writeln!(student, "id\tfamily\tlevel\tplatform\tprompt\thint")?;
    writeln!(
        answers,
        "id\texpected\texplanation\tproof_or_test\tcommon_trap"
    )?;

    for family in &families {
        for variant in 1..=variants {
            let level = ((variant - 1) % 5) + 1;
            let actor = 1 + ((variant * 17 + usize::from(family.code.as_bytes()[0])) % 97);
            let amount =
                1 + ((variant * 7_919 + usize::from(family.code.as_bytes()[1])) % 1_000_003);
            let boundary = (variant * variant + actor * 31) % 65_537;
            let id = format!("RWS-{}-{variant:04}", family.code);
            let prompt = format!(
                "{} Case parameters: actor=A{actor}; amount={amount}; boundary={boundary}; variant={variant}. {}",
                family.scenario,
                level_task(level)
            );
            let expected = format!(
                "{} Variant {variant} must use the supplied case parameters.",
                family.expected
            );
            let explanation = format!(
                "{} Family: {} ({}).",
                family.explanation, family.title, family.slug
            );
            writeln!(
                student,
                "{}\t{}\t{}\t{}\t{}\t{}",
                id,
                family.slug,
                level,
                family.platform,
                clean(&prompt),
                hint(level)
            )?;
            writeln!(
                answers,
                "{}\t{}\t{}\t{}\t{}",
                id,
                clean(&expected),
                clean(&explanation),
                clean(family.proof),
                clean(family.trap)
            )?;
        }
    }
    student.flush()?;
    answers.flush()?;
    Ok(families.len() * variants)
}

fn arguments() -> Result<(PathBuf, usize), String> {
    let mut args = env::args().skip(1);
    let mut out = PathBuf::from("generated");
    let mut variants = DEFAULT_VARIANTS;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out = PathBuf::from(args.next().ok_or("--out needs a directory")?),
            "--variants" => {
                variants = args
                    .next()
                    .ok_or("--variants needs a number")?
                    .parse()
                    .map_err(|_| "--variants must be a positive integer")?;
            }
            "--help" | "-h" => {
                println!("exercise-generator [--out DIR] [--variants N]");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok((out, variants))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (out, variants) = arguments().map_err(io::Error::other)?;
    let count = write_bank(&out, variants)?;
    println!("generated {count} exercises in {}", out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_sixty_four_families_parse() {
        let families = parse_families().expect("family catalog should parse");
        assert_eq!(families.len(), 64);
        assert!(families.iter().all(|family| family.code.len() == 2));
    }

    #[test]
    fn default_count_exceeds_ten_thousand() {
        let families = parse_families().expect("family catalog should parse");
        assert_eq!(families.len() * DEFAULT_VARIANTS, 12_288);
    }
}
