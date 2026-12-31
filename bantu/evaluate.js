// How often does the message contain the file that was really fixed?
// Usage: node bantu/evaluate.js <git clone> [more clones]
//
// Every bug fix in the history is replayed: the engine sees the project as it was before the fix and only
// the first line of the commit message. Then the files that the fix changed are looked up in the result.
// "Without the clue" shows what the same budget finds when the project is ranked by imports alone.
const R = require('./engine.js');
const { bugs } = require('./bugs.js');

const PER_REPO = 25, BUDGET = 15000;
// COMPLAINTS=file.json: { commit: complaint of a beginner in Indonesian }, used in place of the English titles.
const complaints = process.env.COMPLAINTS && JSON.parse(require('node:fs').readFileSync(process.env.COMPLAINTS));

(async () => {
  const total = { n: 0, any: 0, first3: 0, listed: 0, blind: 0, size: 0, ms: 0 };
  for (const dir of process.argv.slice(2)) {
    const sum = { n: 0, any: 0, first3: 0, listed: 0, blind: 0, size: 0, ms: 0 };
    for await (const { sha, said: title, changed, files } of bugs(dir)) {
      const said = complaints ? complaints[sha] : title;
      if (!said) continue;
      const start = performance.now();
      const { message, files: chosen } = R.build({ files, goal: 'error', problem: said, budget: BUDGET });
      const paths = chosen.map((f) => f.path);
      sum.ms += performance.now() - start;
      const blind = R.build({ files, goal: 'error', problem: '', budget: BUDGET }).files.map((f) => f.path);
      sum.n++;
      sum.size += files.length;
      sum.any += changed.some((f) => paths.includes(f));
      sum.first3 += changed.some((f) => paths.slice(0, 3).includes(f));
      sum.listed += changed.some((f) => paths.includes(f) || inList(message, f));
      sum.blind += changed.some((f) => blind.includes(f));
      if (process.env.VERBOSE && !changed.some((f) => paths.includes(f))) console.log(`  missed: ${said} | fixed ${changed} | got ${paths.slice(0, 4)}`);
      if (sum.n >= PER_REPO) break;
    }
    report(dir.split(/[\\/]/).pop(), sum);
    for (const k in total) total[k] += sum[k];
  }
  report('ALL', total);
})();

function report(name, s) {
  const pct = (x) => `${Math.round((100 * x) / s.n)}%`;
  console.log(`${name}: ${s.n} fixes, ~${Math.round(s.size / s.n)} files | fixed file in message ${pct(s.any)}, in first three ${pct(s.first3)}, shown or listed ${pct(s.listed)} | without the clue ${pct(s.blind)} | ${Math.round(s.ms / s.n)} ms`);
}

/** Whether the AI can see that the file exists, so that it can ask for it. */
function inList(message, path) {
  const at = path.lastIndexOf('/') + 1;
  const lines = message.slice(message.indexOf('Semua file:'), message.indexOf('## File yang')).split('\n');
  return lines.some((l) => l === path || (l.startsWith(path.slice(0, at) + ': ') && l.slice(at + 2).split(', ').includes(path.slice(at))));
}
