// Pure logic for the dictation voice test (docs/dictation-voice-test.md): reading the
// output files, blinding them into a score sheet, and turning the filled sheet into a report.
// No file access here, so it can be tested; scripts/voice-test.ts does the I/O.

export type Output = { setup: string; clip: string; text: string };
export type KeyRow = { code: string; setup: string; clip: string };
export type Score = {
  code: string;
  sendable: boolean;
  edits: number;
  meaning: number;
  formatting: boolean | null; // null: not applicable
  overreach: boolean;
};
export type Rules = { baseline: string; sendableGap: number; extraMeaning: number; maxLatency: number };
export const DEFAULT_RULES: Rules = { baseline: 'W', sendableGap: 2, extraMeaning: 1, maxLatency: 1.5 };

// ---- CSV (RFC 4180, as Excel and Google Sheets write it) ----

export function parseCsv(text: string): string[][] {
  if (text.charCodeAt(0) === 0xfeff) text = text.slice(1);
  const firstLine = text.slice(0, text.search(/\r?\n|$/));
  // Excel in some locales saves with semicolons.
  const sep = firstLine.includes(';') && !firstLine.includes(',') ? ';' : ',';
  const rows: string[][] = [];
  let row: string[] = [];
  let cell = '';
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted) {
      if (c === '"' && text[i + 1] === '"') (cell += '"'), i++;
      else if (c === '"') quoted = false;
      else cell += c;
    } else if (c === '"') quoted = true;
    else if (c === sep) row.push(cell), (cell = '');
    else if (c === '\n' || c === '\r') {
      if (c === '\r' && text[i + 1] === '\n') i++;
      row.push(cell), rows.push(row), (row = []), (cell = '');
    } else cell += c;
  }
  if (quoted) throw new Error('CSV ends inside a quoted cell');
  if (cell !== '' || row.length) row.push(cell), rows.push(row);
  return rows.filter((r) => r.some((c) => c.trim() !== ''));
}

// Excel treats a cell starting with = + - @ as a formula. A dictated list starting "- item"
// would show #NAME?, so text cells get a leading apostrophe. Only the script reads them back,
// and it never reads the text columns.
function guard(text: string): string {
  return /^[=+\-@\t\r]/.test(text) ? `'${text}` : text;
}

export function toCsv(rows: string[][]): string {
  const cell = (v: string) => (/[",\r\n;]|^\s|\s$/.test(v) ? `"${v.replace(/"/g, '""')}"` : v);
  // BOM so Excel opens it as UTF-8; CRLF because that's what Windows tools expect.
  return '\ufeff' + rows.map((r) => r.map(cell).join(',')).join('\r\n') + '\r\n';
}

function table(rows: string[][], file: string): Record<string, string>[] {
  if (!rows.length) throw new Error(`${file} is empty`);
  const head = rows[0].map((h) => h.trim().toLowerCase());
  return rows.slice(1).map((r) => Object.fromEntries(head.map((h, i) => [h, (r[i] ?? '').trim()])));
}

function need(rows: Record<string, string>[], cols: string[], file: string) {
  const have = rows.length ? Object.keys(rows[0]) : [];
  const missing = cols.filter((c) => !have.includes(c));
  if (rows.length && missing.length) throw new Error(`${file} is missing column(s): ${missing.join(', ')}`);
}

// ---- outputs/<setup>.txt: "## clip01" then the pasted text, repeated ----

export function clipName(raw: string): string {
  const m = /^clip0*(\d+)$/i.exec(raw.trim());
  if (!m) throw new Error(`"${raw}" isn't a clip name like clip01`);
  return `clip${m[1].padStart(2, '0')}`;
}

// Only "## clipNN" lines are headings. Any other line starting with ## (a Markdown heading that a
// cleanup model wrote, or a typo like "## clp03") stays part of the output, and warn() says so.
export function parseOutputs(setup: string, text: string, warn: (msg: string) => void = () => {}): Output[] {
  const out: Output[] = [];
  let current: Output | null = null;
  const lines = text.replace(/^\ufeff/, '').split(/\r?\n/);
  lines.forEach((line, n) => {
    const head = /^##\s*(clip\d+)\s*$/i.exec(line);
    if (!head && /^##/.test(line))
      warn(`${setup} line ${n + 1}: "${line.trim()}" is kept as output text, not read as a clip heading`);
    if (head) {
      const clip = clipName(head[1]);
      if (out.some((o) => o.clip === clip)) throw new Error(`${setup}: ${clip} appears twice`);
      current = { setup, clip, text: '' };
      out.push(current);
    } else if (current) current.text += (current.text ? '\n' : '') + line;
    else if (line.trim()) throw new Error(`${setup}: line ${n + 1} comes before the first "## clipNN" heading`);
  });
  for (const o of out) o.text = o.text.trim();
  return out;
}

// ---- blinding ----

const LETTERS = 'BCDFGHJKLMNPQRSTVWXZ'; // no vowels, so codes never spell words or look like numbers

export function blind(
  outputs: Output[],
  intended: Map<string, string>,
  rand: (n: number) => number,
): { sheet: string[][]; key: string[][] } {
  const codes = new Set<string>();
  const code = () => {
    for (;;) {
      let c = '';
      for (let i = 0; i < 5; i++) c += LETTERS[rand(LETTERS.length)];
      if (!codes.has(c)) return codes.add(c), c;
    }
  };
  const items = outputs.map((o) => ({ ...o, code: code() }));
  for (let i = items.length - 1; i > 0; i--) {
    const j = rand(i + 1);
    [items[i], items[j]] = [items[j], items[i]];
  }
  const sheet = [['code', 'clip', 'intended', 'output', 'sendable', 'edits', 'meaning_errors', 'formatting', 'overreach', 'notes']];
  for (const it of items)
    sheet.push([it.code, it.clip, guard(intended.get(it.clip) ?? ''), guard(it.text), '', '', '', '', '', '']);
  const key = [['code', 'setup', 'clip'], ...items.map((it) => [it.code, it.setup, it.clip])];
  return { sheet, key };
}

// ---- reading the filled sheet ----

function yesNo(v: string): boolean | undefined {
  const s = v.toLowerCase();
  if (['y', 'yes', '1', 'true'].includes(s)) return true;
  if (['n', 'no', '0', 'false'].includes(s)) return false;
  return undefined;
}

function count(v: string): number | undefined {
  return /^\d+$/.test(v) ? Number(v) : undefined;
}

export function readKey(rows: string[][]): KeyRow[] {
  const t = table(rows, 'key.csv');
  need(t, ['code', 'setup', 'clip'], 'key.csv');
  return t.map((r) => ({ code: r.code, setup: r.setup, clip: r.clip }));
}

// Checks the filled sheet against key.csv as well: every code must appear exactly once.
export function readScores(rows: string[][], key: KeyRow[]): { scores: Score[]; problems: string[] } {
  const t = table(rows, 'scoresheet.csv');
  need(t, ['code', 'sendable', 'edits', 'meaning_errors', 'formatting', 'overreach'], 'scoresheet.csv');
  const scores: Score[] = [];
  const problems: string[] = [];
  const known = new Set(key.map((k) => k.code));
  const seen = new Map<string, number>();
  for (const r of t) seen.set(r.code, (seen.get(r.code) ?? 0) + 1);
  const missing = [...known].filter((c) => !seen.has(c));
  const twice = [...seen].filter(([c, n]) => c && n > 1).map(([c]) => c);
  const strangers = [...seen.keys()].filter((c) => c && !known.has(c));
  if (missing.length) problems.push(`rows missing from the sheet (deleted?): ${missing.join(', ')}`);
  if (twice.length) problems.push(`codes that appear more than once: ${twice.join(', ')}`);
  if (strangers.length) problems.push(`codes not in key.csv: ${strangers.join(', ')}`);
  for (const r of t) {
    const sendable = yesNo(r.sendable);
    const overreach = yesNo(r.overreach || 'n');
    const edits = count(r.edits || (sendable ? '0' : ''));
    const meaning = count(r.meaning_errors || '0');
    const f = r.formatting.toLowerCase();
    const formatting = f === '' || f === 'n/a' || f === 'na' ? null : f === 'pass' ? true : f === 'fail' ? false : undefined;
    const bad = [
      sendable === undefined && 'sendable (y/n)',
      edits === undefined && 'edits (a whole number)',
      meaning === undefined && 'meaning_errors (a whole number)',
      formatting === undefined && 'formatting (pass, fail or blank)',
      overreach === undefined && 'overreach (y/n)',
    ].filter(Boolean);
    if (bad.length) problems.push(`${r.code || '(no code)'}: fill in ${bad.join(', ')}`);
    else if (sendable && (edits! > 0 || meaning! > 0))
      problems.push(`${r.code}: marked sendable but has edits or meaning errors; one of them is wrong`);
    else scores.push({ code: r.code, sendable: sendable!, edits: edits!, meaning: meaning!, formatting: formatting!, overreach: overreach! });
  }
  return { scores, problems };
}

// ---- measures ----

export function words(text: string): string[] {
  // Apostrophes are dropped, straight or curly, so "don't", "don’t" and "dont" all match:
  // cleanup models tend to write curly ones and raw speech models straight ones.
  return text
    .toLowerCase()
    .replace(/['\u2018\u2019\u02bc]/g, '')
    .replace(/[^\p{L}\p{N}]+/gu, ' ')
    .trim()
    .split(/\s+/)
    .filter(Boolean);
}

// Word-level edit distance: substitutions + insertions + deletions.
export function wordEdits(a: string[], b: string[]): number {
  let prev = Array.from({ length: b.length + 1 }, (_, j) => j);
  for (let i = 1; i <= a.length; i++) {
    const cur = [i];
    for (let j = 1; j <= b.length; j++)
      cur[j] = Math.min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
    prev = cur;
  }
  return prev[b.length];
}

export function median(xs: number[]): number | null {
  if (!xs.length) return null;
  const s = [...xs].sort((x, y) => x - y);
  const m = s.length >> 1;
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
}

export function readLatency(rows: string[][]): Map<string, number[]> {
  const t = table(rows, 'latency.csv');
  need(t, ['setup', 'seconds'], 'latency.csv');
  const by = new Map<string, number[]>();
  for (const r of t) {
    const s = Number(r.seconds.replace(',', '.'));
    if (!r.setup || !Number.isFinite(s) || s < 0) throw new Error(`latency.csv: bad row "${r.setup}, ${r.seconds}"`);
    by.set(r.setup, [...(by.get(r.setup) ?? []), s]);
  }
  return by;
}

export type Summary = {
  setup: string;
  clips: string[];
  sendable: number;
  edits: number;
  meaning: number;
  overreach: number;
  formatPass: number;
  formatTotal: number;
  wer: number | null; // rough: against the intended text, so valid rewording counts as errors
  latency: number | null;
  latencyN: number;
};

export function summarize(
  key: KeyRow[],
  scores: Score[],
  outputs: Output[],
  intended: Map<string, string>,
  latency: Map<string, number[]>,
): Summary[] {
  const byCode = new Map(scores.map((s) => [s.code, s]));
  const text = new Map(outputs.map((o) => [`${o.setup}/${o.clip}`, o.text]));
  const setups = [...new Set(key.map((k) => k.setup))];
  return setups.map((setup) => {
    const rows = key.filter((k) => k.setup === setup).map((k) => ({ k, s: byCode.get(k.code) }));
    const scored = rows.filter((r) => r.s).map((r) => ({ clip: r.k.clip, s: r.s! }));
    let errs = 0;
    let ref = 0;
    for (const { clip } of scored) {
      const want = words(intended.get(clip) ?? '');
      errs += wordEdits(want, words(text.get(`${setup}/${clip}`) ?? ''));
      ref += want.length;
    }
    const lat = latency.get(setup) ?? [];
    const fmt = scored.filter((r) => r.s.formatting !== null);
    return {
      setup,
      clips: scored.map((r) => r.clip).sort(),
      sendable: scored.filter((r) => r.s.sendable).length,
      edits: scored.reduce((n, r) => n + r.s.edits, 0),
      meaning: scored.reduce((n, r) => n + r.s.meaning, 0),
      overreach: scored.filter((r) => r.s.overreach).length,
      formatPass: fmt.filter((r) => r.s.formatting).length,
      formatTotal: fmt.length,
      wer: ref ? errs / ref : null,
      latency: median(lat),
      latencyN: lat.length,
    };
  });
}

export type Check = { name: string; ok: boolean | null; detail: string };
export type Verdict = { setup: string; pass: boolean | null; checks: Check[] };

// The decision rule from the plan. null means "can't tell" (missing data), never a pass.
export function decide(summaries: Summary[], rules: Rules): Verdict[] {
  const base = summaries.find((s) => s.setup === rules.baseline);
  if (!base) throw new Error(`no results for the baseline setup "${rules.baseline}"`);
  return summaries
    .filter((s) => s !== base)
    .map((s) => {
      const sameClips = s.clips.join() === base.clips.join();
      const checks: Check[] = [
        {
          name: 'same clips as baseline',
          ok: sameClips,
          detail: sameClips ? `${s.clips.length} clips` : `${s.clips.length} scored vs ${base.clips.length} for ${base.setup}`,
        },
        {
          name: `sendable within ${rules.sendableGap} of ${base.setup}`,
          ok: base.sendable - s.sendable <= rules.sendableGap,
          detail: `${s.sendable} vs ${base.sendable}`,
        },
        {
          name: `meaning errors at most ${base.setup} + ${rules.extraMeaning}`,
          ok: s.meaning <= base.meaning + rules.extraMeaning,
          detail: `${s.meaning} vs ${base.meaning}`,
        },
        { name: 'no overreach', ok: s.overreach === 0, detail: `${s.overreach} clip(s)` },
        {
          name: `median latency ≤ ${rules.maxLatency} s`,
          ok: s.latency === null ? null : s.latency <= rules.maxLatency,
          detail: s.latency === null ? 'not measured' : `${s.latency.toFixed(2)} s over ${s.latencyN}`,
        },
      ];
      const pass = checks.some((c) => c.ok === false) ? false : checks.some((c) => c.ok === null) ? null : true;
      return { setup: s.setup, pass, checks };
    });
}

export function categoryTable(key: KeyRow[], scores: Score[], categories: Map<string, string>): string[][] {
  const byCode = new Map(scores.map((s) => [s.code, s]));
  const setups = [...new Set(key.map((k) => k.setup))];
  const cats = [...new Set(categories.values())];
  return [
    ['category', ...setups],
    ...cats.map((cat) => [
      cat,
      ...setups.map((setup) => {
        const rows = key.filter((k) => k.setup === setup && categories.get(k.clip) === cat && byCode.has(k.code));
        return `${rows.filter((k) => byCode.get(k.code)!.sendable).length}/${rows.length}`;
      }),
    ]),
  ];
}

function md(rows: string[][]): string {
  const [head, ...body] = rows;
  return [head, head.map(() => '---'), ...body].map((r) => `| ${r.join(' | ')} |`).join('\n');
}

export function report(summaries: Summary[], verdicts: Verdict[], rules: Rules, byCategory: string[][] | null): string {
  const pct = (n: number | null) => (n === null ? 'n/a' : `${(n * 100).toFixed(1)}%`);
  const out = [
    '# Dictation voice test results',
    '',
    md([
      ['setup', 'clips', 'sendable as is', 'meaning errors', 'overreach', 'edits', 'formatting', 'rough WER', 'median latency'],
      ...summaries.map((s) => [
        s.setup,
        String(s.clips.length),
        String(s.sendable),
        String(s.meaning),
        String(s.overreach),
        String(s.edits),
        s.formatTotal ? `${s.formatPass}/${s.formatTotal}` : 'n/a',
        pct(s.wer),
        s.latency === null ? 'not measured' : `${s.latency.toFixed(2)} s (${s.latencyN})`,
      ]),
    ]),
    '',
    'Rough WER compares each output with the text you meant, word for word. Valid rewording and',
    '"4:30" against "four thirty" count as errors, so use it to compare setups, not as an accuracy figure.',
    '',
    `## Decision rule (baseline ${rules.baseline})`,
    '',
  ];
  for (const v of verdicts) {
    const word = v.pass === true ? 'passes' : v.pass === false ? 'fails' : "can't be decided yet";
    out.push(`**${v.setup} ${word}.**`, '');
    for (const c of v.checks) out.push(`- ${c.ok === true ? 'pass' : c.ok === false ? 'FAIL' : 'missing'}: ${c.name} (${c.detail})`);
    out.push('');
  }
  if (byCategory) out.push('## Sendable as is, by category', '', md(byCategory), '');
  out.push('Twenty clips can show a large difference, not a small one. A gap of one clip is noise.', '');
  return out.join('\n');
}
