#!/usr/bin/env node
// Every new rule is one more switch in `CampaignOptions`. Where a set of rules is written out whole, the new switch has to
// be added by hand, and two branches that each add one clash in all of those places (35 files, measured 2026-12-27).
// This rewrites each whole set as the rules it turns on plus `..CampaignOptions::NONE`, and drops from a set that leans on
// another of its file the rules already off in it. It changes no meaning.
//
//   node scripts/shorten_rule_lists.mjs           rewrite the sets in packages/, apps/ and tools/
//   node scripts/shorten_rule_lists.mjs --check   only say which files would change (exit 1 if any)
//
// A branch that still has the long lists runs it, commits, and then merges main: both sides then say the same.
// Node, no dependencies. `packages/sim-rust/tests/rule_lists.rs` keeps the lists short.
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
/** Off in a set that was written out whole: a rule from the start, the middle and the end of the list. */
const WHOLE = ['epidemics', 'diet', 'credit'];
/** The two sets of the game itself, which are written with `Self`. `NONE` stays whole: it is what the others lean on. */
const OPENING = /(?<!(?:impl|struct|for|->) )CampaignOptions \{\n|pub const (?:GAME|ALL): Self = Self \{\n/g;

/** Rust text with its sets of rules shortened. Pure. */
export function shorten(text) {
  return withoutRepeats(withoutWholeSets(withoutCounts(text)));
}

/** The lists of rules and of data files, without a length: two branches that both go from 48 to 49 merge into a wrong 49. */
function withoutCounts(text) {
  return text.replace(/^(pub const (?:LAYERS|FILES): )\[(Layer|\(&str, &str\)); \d+\] = \[$/gm, '$1&[$2] = &[');
}

/** A set that says yes or no to every rule: what it turns on, and `NONE` for the rest. */
function withoutWholeSets(text) {
  return eachSet(text, (body, opening) => {
    if (body.includes('..') || !WHOLE.every((rule) => new RegExp(`^\\s*${rule}: \\w+,$`, 'm').test(body))) return body;
    const lines = body.split('\n');
    const indent = lines.find((line) => /: \w+,$/.test(line)).match(/^\s*/)[0];
    const kept = lines.filter((line) => !/^\s*\w+: false,$/.test(line));
    const base = opening.startsWith('pub const') ? 'Self::NONE' : 'CampaignOptions::NONE';
    kept.splice(kept.length - 1, 0, `${indent}..${base}`);
    return kept.join('\n');
  });
}

/** A set that leans on another of its file has no need to turn off what that one never turned on. */
function withoutRepeats(text) {
  const on = new Map([['CampaignOptions::NONE', new Set()]]);
  return eachSet(text, (body, opening, before) => {
    const base = on.get(body.match(/^\s*\.\.([\w:]+)$/m)?.[1]);
    if (!base) return body;
    const kept = body.split('\n').filter((line) => {
      const off = line.match(/^\s*(\w+): false,$/);
      return !off || base.has(off[1]);
    });
    const name = before.match(/const (\w+): CampaignOptions = $/)?.[1];
    const said = [...kept.join('\n').matchAll(/^\s*(\w+): (\w+),$/gm)];
    if (name && said.every(([, , value]) => value === 'true' || value === 'false')) {
      const mine = new Set(base);
      for (const [, rule, value] of said) value === 'true' ? mine.add(rule) : mine.delete(rule);
      on.set(name, mine);
    }
    return kept.join('\n');
  });
}

function eachSet(text, rewrite) {
  let out = '';
  let from = 0;
  for (const match of text.matchAll(OPENING)) {
    const start = match.index + match[0].length;
    if (start < from) continue;
    const end = closing(text, start);
    out += text.slice(from, start) + rewrite(text.slice(start, end), match[0], text.slice(0, match.index));
    from = end;
  }
  return out + text.slice(from);
}

/** Where the brace opened just before `start` closes. */
function closing(text, start) {
  let depth = 1;
  for (let at = start; at < text.length; at += 1) {
    if (text[at] === '{') depth += 1;
    if (text[at] === '}') depth -= 1;
    if (depth === 0) return at;
  }
  throw new Error('a set of rules is not closed');
}

function* rustFiles(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === 'target') continue;
    const path = join(dir, entry.name);
    if (entry.isDirectory()) yield* rustFiles(path);
    else if (entry.name.endsWith('.rs')) yield path;
  }
}

function main() {
  const check = process.argv.includes('--check');
  const changed = [];
  for (const dir of ['packages', 'apps', 'tools']) {
    for (const path of rustFiles(join(ROOT, dir))) {
      const text = readFileSync(path, 'utf8');
      const short = shorten(text);
      if (short === text) continue;
      changed.push(relative(ROOT, path));
      if (!check) writeFileSync(path, short);
    }
  }
  console.log(changed.length === 0 ? 'Every set of rules is short.' : changed.join('\n'));
  if (check && changed.length > 0) process.exitCode = 1;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main();
