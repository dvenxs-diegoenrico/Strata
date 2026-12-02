import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { ESLint } from 'eslint';
import { describe, expect, it } from 'vitest';

const root = join(import.meta.dirname, '..', '..');
const simSrc = join(root, 'packages', 'sim', 'src');

function walk(dir: string): string[] {
  return readdirSync(dir)
    .sort()
    .flatMap((n) => {
      const p = join(dir, n);
      return statSync(p).isDirectory() ? walk(p) : [p];
    });
}

describe('purity of packages/sim', () => {
  it('ESLint flags every forbidden construct in a virtual sim file', async () => {
    const eslint = new ESLint({ cwd: root });
    const bad: [string, RegExp][] = [
      ['const x = Math.random();', /Math\.random/],
      ['const x = Date.now();', /Date/],
      ['const x = performance.now();', /performance/],
      ['const x = Math.sin(1);', /Math\.sin/],
      ['const x = Math.pow(2, 3);', /Math\.pow/],
      ["import fs from 'node:fs'; export default fs;", /Node built-ins/],
      ['setTimeout(() => 1, 1);', /setTimeout/],
      ['export const f = (o: object) => { for (const k in o) void k; };', /for\.\.\.in/],
      ['export const s = [3, 1].sort();', /compare/i],
    ];
    for (const [code, re] of bad) {
      const [res] = await eslint.lintText(code, {
        filePath: join(simSrc, 'kernel', 'clock', 'clock.ts'),
      });
      const messages = res!.messages.map((m) => m.message).join('\n');
      expect(messages, code).toMatch(re);
    }
  });
  it('no forbidden tokens appear in sim sources (belt and braces)', () => {
    const forbidden = /\b(Math\.random|Date\.now|new Date|performance\.now|process\.|require\()/;
    for (const f of walk(simSrc).filter((p) => p.endsWith('.ts') && !p.endsWith('.test.ts'))) {
      const text = readFileSync(f, 'utf8')
        .replace(/\/\/.*$/gm, '')
        .replace(/\/\*[\s\S]*?\*\//g, '');
      expect(forbidden.test(text), relative(root, f)).toBe(false);
    }
  });
  it("sim's only runtime dependency is zod", () => {
    const pkg = JSON.parse(readFileSync(join(root, 'packages', 'sim', 'package.json'), 'utf8')) as {
      dependencies: Record<string, string>;
    };
    expect(Object.keys(pkg.dependencies)).toEqual(['zod']);
  });
});
