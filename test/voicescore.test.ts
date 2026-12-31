import { describe, expect, it } from 'vitest';
import {
  DEFAULT_RULES,
  blind,
  categoryTable,
  clipName,
  decide,
  median,
  parseCsv,
  parseOutputs,
  readKey,
  readLatency,
  readScores,
  report,
  summarize,
  toCsv,
  wordEdits,
  words,
  type Output,
} from '../scripts/voicescore.ts';

// Deterministic stand-in for crypto.randomInt.
function seq(seed = 7) {
  let s = seed;
  return (n: number) => ((s = (s * 1103515245 + 12345) % 2 ** 31), s % n);
}

describe('csv', () => {
  it('round-trips commas, quotes, newlines and unicode', () => {
    const rows = [
      ['code', 'output'],
      ['BCDFG', 'Hi, "Bob"\nline two'],
      ['HJKLM', 'naïve café 2,500 ₹'],
    ];
    expect(parseCsv(toCsv(rows))).toEqual(rows);
  });

  it('reads what Excel writes: BOM, CRLF, semicolons, trailing blank rows', () => {
    const text = '\ufeffcode;sendable;edits\r\nBCDFG;y;0\r\n;;\r\n';
    expect(parseCsv(text)).toEqual([
      ['code', 'sendable', 'edits'],
      ['BCDFG', 'y', '0'],
    ]);
  });

  it('rejects an unterminated quote', () => {
    expect(() => parseCsv('a,b\n"open,1\n')).toThrow(/quoted/);
  });
});

describe('outputs files', () => {
  it('splits on ## clip headings and normalises names', () => {
    const got = parseOutputs('H0', '## clip1\nhello there\n\n## Clip02\n- first\n- second\n');
    expect(got).toEqual([
      { setup: 'H0', clip: 'clip01', text: 'hello there' },
      { setup: 'H0', clip: 'clip02', text: '- first\n- second' },
    ]);
  });

  it('keeps other ## lines as text and warns about them', () => {
    const warnings: string[] = [];
    const got = parseOutputs('O', '## clip01\n## Next steps\n- ship it\n## clp02\nmore', (m) => warnings.push(m));
    expect(got).toEqual([{ setup: 'O', clip: 'clip01', text: '## Next steps\n- ship it\n## clp02\nmore' }]);
    expect(warnings).toHaveLength(2);
    expect(warnings[1]).toMatch(/line 4: "## clp02"/);
  });

  it('rejects text before the first heading and duplicate clips', () => {
    expect(() => parseOutputs('W', 'stray\n## clip01\nx')).toThrow(/before the first/);
    expect(() => parseOutputs('W', '## clip01\na\n## clip1\nb')).toThrow(/twice/);
  });

  it('rejects clip files with names that are not clips', () => {
    expect(() => clipName('intro')).toThrow(/clip01/);
  });
});

const intended = new Map([
  ['clip01', 'Push the call to 4:30.'],
  ['clip02', "Don't deploy on Friday."],
]);
const outs: Output[] = [
  { setup: 'W', clip: 'clip01', text: 'Push the call to 4:30.' },
  { setup: 'W', clip: 'clip02', text: "Don't deploy on Friday." },
  { setup: 'H0', clip: 'clip01', text: 'um push the call to four thirty' },
  { setup: 'H0', clip: 'clip02', text: '=deploy on friday' },
];

describe('blind', () => {
  const { sheet, key } = blind(outs, intended, seq());

  it('gives every output a unique letter code and keeps setups out of the sheet', () => {
    const codes = sheet.slice(1).map((r) => r[0]);
    expect(new Set(codes).size).toBe(4);
    for (const c of codes) expect(c).toMatch(/^[BCDFGHJKLMNPQRSTVWXZ]{5}$/);
    expect(sheet[0]).not.toContain('setup');
    expect(sheet.flat()).not.toContain('H0');
    expect(key.slice(1).map((r) => r[1]).sort()).toEqual(['H0', 'H0', 'W', 'W']);
  });

  it('stops Excel reading dictated text as a formula', () => {
    const row = sheet.find((r) => r[3].includes('deploy on friday'))!;
    expect(row[3]).toBe("'=deploy on friday");
  });

  it('key and sheet agree on which clip each code is', () => {
    const k = new Map(key.slice(1).map((r) => [r[0], r[2]]));
    for (const r of sheet.slice(1)) expect(k.get(r[0])).toBe(r[1]);
  });
});

describe('score sheet', () => {
  const head = ['code', 'clip', 'intended', 'output', 'sendable', 'edits', 'meaning_errors', 'formatting', 'overreach', 'notes'];
  const keyOf = (...codes: string[]) => codes.map((code) => ({ code, setup: 'W', clip: 'clip01' }));

  it('fills sensible defaults and reports what is missing', () => {
    const { scores, problems } = readScores(
      [
        head,
        ['AAAAA', 'clip01', '', '', 'y', '', '', '', '', ''],
        ['BBBBB', 'clip02', '', '', 'n', '', '', '', '', ''],
        ['CCCCC', 'clip02', '', '', 'maybe', '2', '0', 'odd', 'n', ''],
      ],
      keyOf('AAAAA', 'BBBBB', 'CCCCC'),
    );
    expect(scores).toEqual([{ code: 'AAAAA', sendable: true, edits: 0, meaning: 0, formatting: null, overreach: false }]);
    expect(problems[0]).toMatch(/BBBBB: fill in edits/);
    expect(problems[1]).toMatch(/CCCCC: fill in sendable.*formatting/);
  });

  it('flags a sendable output that also has edits', () => {
    const { problems } = readScores([head, ['AAAAA', 'clip01', '', '', 'y', '3', '0', '', 'n', '']], keyOf('AAAAA'));
    expect(problems[0]).toMatch(/one of them is wrong/);
  });

  it('names deleted, repeated and unknown rows', () => {
    const row = (code: string) => [code, 'clip01', '', '', 'y', '0', '0', '', 'n', ''];
    const { problems } = readScores([head, row('AAAAA'), row('AAAAA'), row('ZZZZZ')], keyOf('AAAAA', 'BBBBB'));
    expect(problems).toEqual([
      'rows missing from the sheet (deleted?): BBBBB',
      'codes that appear more than once: AAAAA',
      'codes not in key.csv: ZZZZZ',
    ]);
  });
});

describe('measures', () => {
  it('counts word edits after normalising case and punctuation', () => {
    expect(words("Don't deploy, on FRIDAY!")).toEqual(['dont', 'deploy', 'on', 'friday']);
    // Curly apostrophes from cleanup models must not count as errors.
    expect(wordEdits(words("I don't think we're ready"), words('I don\u2019t think we\u2019re ready'))).toBe(0);
    expect(wordEdits(words('a b c'), words('a x c d'))).toBe(2);
    expect(wordEdits([], words('a b'))).toBe(2);
  });

  it('takes the median of odd, even and empty lists', () => {
    expect(median([3, 1, 2])).toBe(2);
    expect(median([4, 1, 3, 2])).toBe(2.5);
    expect(median([])).toBeNull();
  });

  it('reads latency with comma decimals and rejects junk', () => {
    expect(readLatency([['setup', 'seconds'], ['W', '0,8'], ['W', '1.2']]).get('W')).toEqual([0.8, 1.2]);
    expect(() => readLatency([['setup', 'seconds'], ['W', 'fast']])).toThrow(/bad row/);
  });
});

describe('decision rule', () => {
  const key = readKey([
    ['code', 'setup', 'clip'],
    ['W1', 'W', 'clip01'],
    ['W2', 'W', 'clip02'],
    ['H1', 'H0', 'clip01'],
    ['H2', 'H0', 'clip02'],
  ]);
  const scores = [
    { code: 'W1', sendable: true, edits: 0, meaning: 0, formatting: true, overreach: false },
    { code: 'W2', sendable: true, edits: 0, meaning: 0, formatting: null, overreach: false },
    { code: 'H1', sendable: false, edits: 3, meaning: 0, formatting: false, overreach: false },
    { code: 'H2', sendable: false, edits: 2, meaning: 1, formatting: null, overreach: false },
  ];

  it('summarises each setup', () => {
    const [w, h] = summarize(key, scores, outs, intended, new Map([['W', [0.7, 0.9]]]));
    expect(w).toMatchObject({ setup: 'W', sendable: 2, meaning: 0, formatPass: 1, formatTotal: 1, wer: 0, latency: 0.8 });
    expect(h).toMatchObject({ setup: 'H0', sendable: 0, edits: 5, meaning: 1, formatPass: 0, latency: null });
    expect(h.wer).toBeGreaterThan(0);
  });

  it('passes within the thresholds and treats missing latency as undecided, not a pass', () => {
    const s = summarize(key, scores, outs, intended, new Map());
    const [v] = decide(s, DEFAULT_RULES);
    expect(v.setup).toBe('H0');
    expect(v.checks.find((c) => c.name.startsWith('sendable'))!.ok).toBe(true); // gap of 2 is allowed
    expect(v.checks.find((c) => c.name.startsWith('meaning'))!.ok).toBe(true); // 1 <= 0 + 1
    expect(v.pass).toBeNull();
  });

  it('fails when a threshold is crossed', () => {
    const s = summarize(key, scores, outs, intended, new Map([['H0', [2.5]]]));
    const [v] = decide(s, { ...DEFAULT_RULES, sendableGap: 1 });
    expect(v.pass).toBe(false);
    expect(v.checks.filter((c) => c.ok === false).map((c) => c.name)).toEqual([
      'sendable within 1 of W',
      'median latency ≤ 1.5 s',
    ]);
  });

  it('will not compare setups scored on different clips', () => {
    const s = summarize(key, scores.slice(0, 3), outs, intended, new Map([['H0', [1]]]));
    const [v] = decide(s, DEFAULT_RULES);
    expect(v.pass).toBe(false);
    expect(v.checks[0].detail).toBe('1 scored vs 2 for W');
  });

  it('needs the baseline to exist', () => {
    const s = summarize(key, scores, outs, intended, new Map());
    expect(() => decide(s, { ...DEFAULT_RULES, baseline: 'Wispr' })).toThrow(/baseline/);
  });

  it('writes a report with per-category counts', () => {
    const s = summarize(key, scores, outs, intended, new Map());
    const cats = categoryTable(key, scores, new Map([['clip01', 'chat'], ['clip02', 'chat']]));
    expect(cats).toEqual([
      ['category', 'W', 'H0'],
      ['chat', '2/2', '0/2'],
    ]);
    const text = report(s, decide(s, DEFAULT_RULES), DEFAULT_RULES, cats);
    expect(text).toContain("**H0 can't be decided yet.**");
    expect(text).toContain('| chat | 2/2 | 0/2 |');
    expect(text).not.toContain('—');
  });
});
