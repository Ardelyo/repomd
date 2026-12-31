// How often does the message contain the file that was really fixed?
// Usage: node bantu/evaluate.js <git clone> [more clones]
//
// Every bug fix in the history is replayed: the engine sees the project as it was before the fix and only
// the first line of the commit message. Then the files that the fix changed are looked up in the result.
// "Without the clue" shows what the same budget finds when the project is ranked by imports alone.
const { execFileSync } = require('node:child_process');
const R = require('./engine.js');

const PER_REPO = 25, BUDGET = 15000;
const git = (dir, ...args) => execFileSync('git', ['-C', dir, ...args], { maxBuffer: 1 << 30 });
const source = /\.(jsx?|tsx?|vue|svelte|py|php|rb|go|css|scss)$/;
const test = /(^|\/)(tests?|__tests__|e2e|cypress)\/|\.(test|spec)\./;

(async () => {
  const total = { n: 0, any: 0, first3: 0, blind: 0, size: 0, ms: 0 };
  for (const dir of process.argv.slice(2)) {
    const sum = { n: 0, any: 0, first3: 0, blind: 0, size: 0, ms: 0 };
    const log = git(dir, 'log', '--no-merges', '--format=%H %s').toString().split('\n');
    for (const line of log) {
      if (sum.n >= PER_REPO) break;
      const [sha, title] = [line.slice(0, 40), line.slice(41)];
      const said = title.replace(/^\w+(\([^)]*\))?!?:\s*/, '').replace(/\(#\d+\)/g, '').trim();
      if (!/^(fix|bugfix|perbaik)/i.test(title) || said.split(' ').length < 4) continue;
      let changed, zip;
      try {
        changed = git(dir, 'diff', '--name-only', '--diff-filter=M', `${sha}^`, sha).toString().split('\n').filter((f) => source.test(f) && !test.test(f));
        if (!changed.length || changed.length > 5) continue;
        zip = git(dir, 'archive', '--format=zip', `${sha}^`);
      } catch {
        continue; // the parent is outside a shallow clone
      }
      const files = await R.unzip(new Uint8Array(zip));
      const start = performance.now();
      const paths = R.build({ files, goal: 'error', problem: said, budget: BUDGET }).files.map((f) => f.path);
      sum.ms += performance.now() - start;
      const blind = R.build({ files, goal: 'error', problem: '', budget: BUDGET }).files.map((f) => f.path);
      sum.n++;
      sum.size += files.length;
      sum.any += changed.some((f) => paths.includes(f));
      sum.first3 += changed.some((f) => paths.slice(0, 3).includes(f));
      sum.blind += changed.some((f) => blind.includes(f));
      if (process.env.VERBOSE && !changed.some((f) => paths.includes(f))) console.log(`  missed: ${said} | fixed ${changed} | got ${paths.slice(0, 4)}`);
    }
    report(dir.split(/[\\/]/).pop(), sum);
    for (const k in total) total[k] += sum[k];
  }
  report('ALL', total);
})();

function report(name, s) {
  const pct = (x) => `${Math.round((100 * x) / s.n)}%`;
  console.log(`${name}: ${s.n} fixes, ~${Math.round(s.size / s.n)} files | fixed file in message ${pct(s.any)}, in first three ${pct(s.first3)} | without the clue ${pct(s.blind)} | ${Math.round(s.ms / s.n)} ms`);
}
