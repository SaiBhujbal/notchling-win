import { describe, expect, it } from 'vitest';
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import readline from 'node:readline';

// The Windows helper (native/win), driven over its stdio protocol. Runs on Windows once
// `npm run build:win-helper` has built it; the pure logic has its own tests (cargo test).
const BIN = path.join(import.meta.dirname, '../native/.build/bob-hands.exe');

describe.skipIf(process.platform !== 'win32' || !fs.existsSync(BIN))('windows helper', () => {
  it('answers the protocol the server speaks', async () => {
    const p = spawn(BIN, [], { stdio: ['pipe', 'pipe', 'inherit'] });
    const replies = new Map<number, Record<string, unknown>>();
    const events: Record<string, unknown>[] = [];
    readline.createInterface({ input: p.stdout! }).on('line', (line) => {
      const msg = JSON.parse(line);
      if (msg.event) events.push(msg); else replies.set(msg.id, msg);
    });
    const ask = (id: number, req: object) => p.stdin!.write(JSON.stringify({ id, ...req }) + '\n');
    ask(1, { op: 'info' });
    ask(2, { op: 'key', text: 'hyper+q' });
    ask(3, { op: 'frobnicate' });
    ask(4, { op: 'taskbar' });
    ask(5, { op: 'pin', hwnd: '1' });
    for (let i = 0; i < 50 && replies.size < 5; i++) await new Promise((r) => setTimeout(r, 100));
    p.stdin!.end();
    expect(replies.get(1)).toMatchObject({ ok: true, platform: 'win32', accessibility: true });
    expect(Number(replies.get(1)!.width)).toBeGreaterThan(0);
    expect(replies.get(2)!.error).toMatch(/unknown key/);
    expect(replies.get(3)!.error).toMatch(/not on Windows yet/);
    expect(replies.get(4)).toHaveProperty('mode');
    expect(replies.get(5)!.error).toMatch(/no window/);
    expect(events.every((e) => typeof e.event === 'string')).toBe(true);
    await new Promise((r) => p.once('exit', r));   // stdin closed: it quits on its own
  }, 15_000);
});
