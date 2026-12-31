#!/usr/bin/env node
// Scoring for the dictation voice test. See docs/dictation-voice-test.md for the whole procedure.
//
//   node scripts/voice-test.ts blind  <folder>            outputs -> shuffled scoresheet.csv + key.csv
//   node scripts/voice-test.ts report <folder> [options]  filled scoresheet.csv -> report.md
//
// The folder holds:
//   clips/clipNN.txt         the text you meant to say, one file per clip
//   outputs/<setup>.txt      each setup's outputs, as "## clip01" followed by the pasted text
//   latency.csv              optional: setup,seconds (one row per live clip)
//   categories.csv           optional: clip,category
//
// report options: --baseline W  --sendable-gap 2  --extra-meaning 1  --max-latency 1.5
import fs from 'node:fs';
import path from 'node:path';
import { randomInt } from 'node:crypto';
import {
  DEFAULT_RULES,
  blind,
  categoryTable,
  clipName,
  decide,
  parseCsv,
  parseOutputs,
  readKey,
  readLatency,
  readScores,
  report,
  summarize,
  toCsv,
  type Output,
  type Rules,
} from './voicescore.ts';

function fail(msg: string): never {
  console.error(msg);
  process.exit(1);
}

const USAGE =
  'usage: node scripts/voice-test.ts blind <folder> [--force]\n' +
  '       node scripts/voice-test.ts report <folder> [--baseline W] [--sendable-gap 2] [--extra-meaning 1] [--max-latency 1.5]';
const [cmd, dir, ...rest] = process.argv.slice(2);
if ((cmd !== 'blind' && cmd !== 'report') || !dir) fail(USAGE);

// Strict options: a mistyped flag must stop the run, or the decision rule would quietly use defaults.
const opts = new Map<string, string>();
for (let i = 0; i < rest.length; i++) {
  const name = rest[i];
  const allowed = cmd === 'blind' ? ['--force'] : ['--baseline', '--sendable-gap', '--extra-meaning', '--max-latency'];
  if (!allowed.includes(name)) fail(`unknown option "${name}"\n${USAGE}`);
  if (name === '--force') opts.set(name, '');
  else {
    const value = rest[++i];
    if (value === undefined || value.startsWith('--')) fail(`${name} needs a value`);
    opts.set(name, value);
  }
}
const at = (...p: string[]) => path.join(dir, ...p);
const read = (file: string) => fs.readFileSync(file, 'utf8');

function intended(): Map<string, string> {
  const folder = at('clips');
  if (!fs.existsSync(folder)) fail(`${folder} not found: put clipNN.txt files with the text you meant there`);
  const map = new Map<string, string>();
  for (const f of fs.readdirSync(folder).filter((f) => /\.txt$/i.test(f)))
    map.set(clipName(path.basename(f, path.extname(f))), read(path.join(folder, f)).replace(/^\ufeff/, '').trim());
  if (!map.size) fail(`no clipNN.txt files in ${folder}`);
  return map;
}

function outputs(clips: Map<string, string>): Output[] {
  const folder = at('outputs');
  if (!fs.existsSync(folder)) fail(`${folder} not found: put one <setup>.txt per setup there`);
  const all: Output[] = [];
  for (const f of fs.readdirSync(folder).filter((f) => /\.txt$/i.test(f))) {
    const setup = path.basename(f, path.extname(f));
    const got = parseOutputs(setup, read(path.join(folder, f)), (msg) => console.warn(`warning: ${msg}`));
    const unknown = got.filter((o) => !clips.has(o.clip)).map((o) => o.clip);
    if (unknown.length) fail(`${f}: no clips/${unknown.join('.txt, clips/')}.txt for these outputs`);
    const missing = [...clips.keys()].filter((c) => !got.some((o) => o.clip === c));
    if (missing.length) console.warn(`warning: ${f} has no output for ${missing.join(', ')}`);
    all.push(...got);
  }
  if (!all.length) fail(`no outputs found in ${folder}`);
  return all;
}

function flag(name: string, fallback: number): number {
  const raw = opts.get(`--${name}`);
  if (raw === undefined) return fallback;
  const v = Number(raw);
  if (raw.trim() === '' || !Number.isFinite(v) || v < 0) fail(`--${name} needs a number, got "${raw}"`);
  return v;
}

try {
  const clips = intended();
  const outs = outputs(clips);

  if (cmd === 'blind') {
    const sheet = at('scoresheet.csv');
    // Check key.csv too: a scored sheet saved under another name (say, .xlsx) still needs the old key.
    const existing = [sheet, at('key.csv')].filter((f) => fs.existsSync(f));
    if (existing.length && !opts.has('--force'))
      fail(`${existing.join(' and ')} already exist(s). Blinding again makes new codes, so any sheet already scored could no longer be matched to its setups. If you haven't scored anything yet, run again with --force.`);
    const b = blind(outs, clips, randomInt);
    fs.writeFileSync(sheet, toCsv(b.sheet));
    fs.writeFileSync(at('key.csv'), toCsv(b.key));
    const setups = new Set(outs.map((o) => o.setup));
    console.log(`Wrote ${b.sheet.length - 1} outputs from ${setups.size} setups to ${sheet}.`);
    console.log("Score it without opening key.csv. Fill sendable (y/n), edits, meaning_errors, formatting (pass/fail/blank), overreach (y/n).");
  } else {
    const rules: Rules = {
      baseline: opts.get('--baseline') ?? DEFAULT_RULES.baseline,
      sendableGap: flag('sendable-gap', DEFAULT_RULES.sendableGap),
      extraMeaning: flag('extra-meaning', DEFAULT_RULES.extraMeaning),
      maxLatency: flag('max-latency', DEFAULT_RULES.maxLatency),
    };
    const key = readKey(parseCsv(read(at('key.csv'))));
    const { scores, problems } = readScores(parseCsv(read(at('scoresheet.csv'))), key);
    if (problems.length) fail(`The score sheet isn't finished:\n  ${problems.join('\n  ')}`);
    const latency = fs.existsSync(at('latency.csv')) ? readLatency(parseCsv(read(at('latency.csv')))) : new Map<string, number[]>();
    const setups = new Set(key.map((k) => k.setup));
    for (const name of latency.keys())
      if (!setups.has(name))
        console.warn(`warning: latency.csv has rows for "${name}", which matches no outputs file (${[...setups].join(', ')}); they are ignored`);
    let byCategory = null;
    if (fs.existsSync(at('categories.csv'))) {
      const cats = new Map(parseCsv(read(at('categories.csv'))).slice(1).map((r) => [clipName(r[0]), (r[1] ?? '').trim()]));
      byCategory = categoryTable(key, scores, cats);
    }
    const summaries = summarize(key, scores, outs, clips, latency);
    const text = report(summaries, decide(summaries, rules), rules, byCategory);
    fs.writeFileSync(at('report.md'), text);
    console.log(text);
    console.log(`Saved to ${at('report.md')}`);
  }
} catch (e) {
  fail(`error: ${(e as Error).message}`);
}
