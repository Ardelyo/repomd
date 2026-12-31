// Does an AI answer better with the message from this page? Asks real models on Vertex AI. Costs a little money.
// Usage: VERTEX_PROJECT=<id> node bantu/ai-test.js <results.json> <git clone> [more clones]
//
// Every case is a real bug fix. A model first turns the title into the complaint of a beginner, in Indonesian,
// without seeing the fix. Then each model gets the complaint in two ways:
//   polos   only the complaint
//   repomd  the message from the page and, while the answer asks for files, up to three follow-up messages with them
// SKIP=<older results.json> leaves out the bugs that were already used there.
// A judge compares each answer with the real fix. It is not told which way the answer came from.
const fs = require('node:fs');
const { execSync } = require('node:child_process');
const R = require('./engine.js');
const { bugs, git } = require('./bugs.js');

const [out, ...dirs] = process.argv.slice(2);
const PER_REPO = Number(process.env.PER_REPO || 3), BUDGET = 15000;
const MODELS = ['gemini-3.5-flash-lite', 'gemini-helium'], JUDGE = 'gemini-helium';
const token = execSync('gcloud auth print-access-token', { stdio: ['ignore', 'pipe', 'ignore'] }).toString().trim();
const store = fs.existsSync(out) ? JSON.parse(fs.readFileSync(out)) : { usage: {}, cases: {} };
const skip = process.env.SKIP ? JSON.parse(fs.readFileSync(process.env.SKIP)).cases : {};
const save = () => fs.writeFileSync(out, JSON.stringify(store, null, 1));

async function ask(model, talk, json) {
  const url = `https://aiplatform.googleapis.com/v1/projects/${process.env.VERTEX_PROJECT}/locations/global/publishers/google/models/${model}:generateContent`;
  const body = { contents: [].concat(talk).map((text, i) => ({ role: i % 2 ? 'model' : 'user', parts: [{ text }] })), generationConfig: { maxOutputTokens: 12000, ...(json && { responseMimeType: 'application/json', responseSchema: json }) } };
  for (let attempt = 0; ; attempt++) {
    const r = await fetch(url, { method: 'POST', headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' }, body: JSON.stringify(body), signal: AbortSignal.timeout(180000) }).catch((e) => ({ ok: false, status: 0, text: () => e.message }));
    if (r.ok) {
      const d = await r.json();
      const u = (store.usage[model] ||= { calls: 0, in: 0, out: 0 });
      u.calls++, (u.in += d.usageMetadata.promptTokenCount || 0), (u.out += (d.usageMetadata.candidatesTokenCount || 0) + (d.usageMetadata.thoughtsTokenCount || 0));
      const answer = (d.candidates?.[0]?.content?.parts || []).filter((p) => !p.thought).map((p) => p.text || '').join('');
      return json ? JSON.parse(answer) : answer;
    }
    if (attempt >= 4 || ![0, 429, 500, 503].includes(r.status)) throw new Error(`${model} ${r.status} ${(await r.text()).slice(0, 300)}`);
    await new Promise((ok) => setTimeout(ok, 2000 * 2 ** attempt));
  }
}

const complaint = (title) => `Judul perbaikan bug dari programmer: "${title}"

Tulis keluhan yang akan ditulis pemakai AI pemula yang bukan programmer, dalam bahasa Indonesia santai, satu atau dua kalimat, SEBELUM bug itu diperbaiki. Ceritakan hanya yang terlihat di layar. Jangan menyebut penyebab, solusi, nama file, atau nama fungsi. Jangan menambah fakta yang tidak ada di judul. Kalau judulnya bukan masalah yang bisa terlihat oleh pemakai, isi "terlihat" dengan false.`;

const judge = (c, answer) => `Kamu menilai jawaban AI atas sebuah bug. Perbaikan yang benar sudah diketahui.

KELUHAN PEMAKAI:
${c.problem}

JUDUL PERBAIKAN ASLI: ${c.said}

PERBAIKAN ASLI (diff):
${c.diff}

JAWABAN YANG DINILAI:
<<<
${answer}
>>>

Pilih satu nilai:
- "benar": menunjuk penyebab yang sama dengan perbaikan asli, dan perubahan yang diusulkan akan menghilangkan bug itu di kode ini. Cara menulisnya boleh berbeda.
- "sebagian": tempat atau penyebabnya tepat, tapi perubahannya kurang lengkap atau belum tentu berhasil.
- "bertanya": tidak mengusulkan perbaikan yang salah, tapi meminta file atau informasi yang memang diperlukan.
- "salah": penyebabnya lain, menebak secara umum, atau mengarang kode yang tidak ada.
Bersikap ketat. Jawaban yang terdengar masuk akal tapi tidak sesuai kode asli adalah "salah".`;

const text = { type: 'STRING' };
const VERDICT = { type: 'OBJECT', properties: { alasan: text, nilai: { type: 'STRING', enum: ['benar', 'sebagian', 'bertanya', 'salah'] } }, required: ['alasan', 'nilai'], propertyOrdering: ['alasan', 'nilai'] };
const COMPLAINT = { type: 'OBJECT', properties: { terlihat: { type: 'BOOLEAN' }, keluhan: text }, required: ['terlihat', 'keluhan'] };

/** Runs the jobs a few at a time. */
async function pool(jobs, size = 24) {
  await Promise.all(Array.from({ length: size }, async () => {
    for (let job; (job = jobs.shift()); ) await job().catch((e) => console.error('gagal:', e.message)), save();
  }));
}

(async () => {
  const jobs = [];
  await Promise.all(dirs.map(async (dir) => {
    const repo = dir.split(/[\\/]/).pop();
    let n = 0;
    for await (const { sha, said, changed, files } of bugs(dir, 3)) {
      const diff = git(dir, 'diff', `${sha}^`, sha, '--', ...changed).toString();
      if (diff.length > 12000) continue;
      const id = `${repo}@${sha.slice(0, 10)}`;
      if (skip[id]) continue;
      const c = (store.cases[id] ||= { said, changed, diff, ...(await ask(JUDGE, complaint(said), COMPLAINT)), answers: {} });
      if (!c.terlihat) continue;
      c.problem = c.keluhan;
      const good = R.build({ files, goal: 'error', problem: c.problem, budget: BUDGET });
      c.picked = good.files.map((f) => f.path);
      c.found = changed.some((f) => c.picked.includes(f));
      const uses = good.message.match(/^Memakai: .*$/m)?.[0] || '';
      const ways = {
        polos: `Aplikasiku bermasalah, tolong bantu perbaiki. ${uses}\n\n${c.problem}`,
        repomd: good.message,
      };
      for (const model of MODELS) for (const [way, message] of Object.entries(ways)) {
        const key = `${model}|${way}`;
        if (c.answers[key]?.nilai) continue;
        jobs.push(async () => {
          const talk = [message, await ask(model, message)];
          const sent = good.files.filter((f) => !f.part).map((f) => f.path), asked = [];
          let verdict;
          // Like a person at the page: send the files, and go on while the AI still asks for more.
          for (let turn = 1; ; turn++) {
            const more = way === 'repomd' && turn < 4 && (turn === 1 || verdict.nilai === 'bertanya') ? R.followUp({ files, reply: talk.at(-1), budget: BUDGET, sent }) : { files: [] };
            if (turn > 1 && !more.files.length) break;
            if (more.files.length) {
              asked.push(...more.files.map((f) => f.path));
              sent.push(...more.files.filter((f) => !f.part).map((f) => f.path));
              talk.push(more.message, await ask(model, talk.concat(more.message)));
            }
            verdict = await ask(JUDGE, judge(c, talk.at(-1)), VERDICT);
          }
          c.answers[key] = { asked, turns: talk.length / 2, answer: talk.at(-1), ...verdict };
        });
      }
      if (++n >= PER_REPO) break;
    }
  }));
  save();
  console.log(`${jobs.length} pertanyaan`);
  await pool(jobs);

  const cases = Object.values(store.cases).filter((c) => c.terlihat && c.problem);
  console.log(`${cases.length} bug | file yang benar ikut di pesan pertama: ${cases.filter((c) => c.found).length}`);
  for (const model of MODELS) for (const way of ['polos', 'repomd']) {
    const got = cases.map((c) => c.answers[`${model}|${way}`]?.nilai);
    const seen = way === 'repomd' ? ` | file yang benar akhirnya terlihat: ${cases.filter((c) => c.changed.some((f) => c.picked.includes(f) || c.answers[`${model}|${way}`]?.asked?.includes(f))).length}` : '';
    console.log(`${model} ${way}: ${['benar', 'sebagian', 'bertanya', 'salah', undefined].map((v) => `${v || 'gagal'} ${got.filter((g) => g === v).length}`).join(', ')}${seen}`);
  }
  console.log(JSON.stringify(store.usage));
})();
