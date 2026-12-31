// Replays real bug fixes from a git history, newest first.
const { execFileSync } = require('node:child_process');
const R = require('./engine.js');

const git = (dir, ...args) => execFileSync('git', ['-C', dir, ...args], { maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'ignore'] });
const source = /\.(jsx?|tsx?|vue|svelte|py|php|rb|go|css|scss)$/;
const test = /(^|\/)(tests?|__tests__|e2e|cypress)\/|\.(test|spec)\./;

/** Yields { sha, said, changed, files }: the project before the fix, and the files that the fix changed. */
async function* bugs(dir, most = 5) {
  const seen = new Set();
  for (const line of git(dir, 'log', '--no-merges', '--format=%H %s').toString().split('\n')) {
    const [sha, title] = [line.slice(0, 40), line.slice(41)];
    const said = title.replace(/^\w+(\([^)]*\))?!?:\s*/, '').replace(/\(#\d+\)/g, '').trim();
    if (!/^(fix|bugfix|perbaik)/i.test(title) || said.split(' ').length < 4 || seen.has(said)) continue;
    seen.add(said);
    let changed, zip;
    try {
      changed = git(dir, 'diff', '--name-only', '--diff-filter=M', `${sha}^`, sha).toString().split('\n').filter((f) => source.test(f) && !test.test(f));
      if (!changed.length || changed.length > most) continue;
      zip = git(dir, 'archive', '--format=zip', `${sha}^`);
    } catch {
      continue; // the parent is outside a shallow clone
    }
    yield { sha, said, changed, files: await R.unzip(new Uint8Array(zip)) };
  }
}

module.exports = { bugs, git };
