// node --test bantu/
const test = require('node:test');
const assert = require('node:assert/strict');
const zlib = require('node:zlib');
const R = require('./engine.js');

const filler = (n) => Array.from({ length: n }, (_, i) => `  const baris${i} = ${i};`).join('\n');
const app = {
  'package.json': '{"name":"warung","dependencies":{"react":"18","@supabase/supabase-js":"2","vite":"5"}}',
  'src/App.tsx': "import { Cart } from './pages/Cart';\nexport default function App() { return <Cart />; }\n",
  'src/pages/Cart.tsx': "import { useCart } from '../hooks/useCart';\nexport function Cart() {\n  const { items } = useCart();\n  return <ul>{items.map((i) => <li>{i.name}</li>)}</ul>;\n}\n",
  'src/hooks/useCart.ts': "import { supabase } from '../lib/supabase';\nexport function useCart() {\n  return { items: undefined };\n}\n",
  'src/lib/supabase.ts': "export const supabase = createClient(import.meta.env.VITE_SUPABASE_URL);\n",
  'src/pages/Login.tsx': 'export function Login() {\n  return <form>Password</form>;\n}\n',
  'src/pages/About.tsx': 'export function About() {\n  return <p>Tentang</p>;\n}\n',
};
const files = (o) => Object.entries(o).map(([path, text]) => ({ path, text }));
const build = (over = {}, extra = {}) =>
  R.build({ files: files({ ...app, ...extra }), goal: 'error', problem: '', tried: '', budget: 15000, ...over });
const shown = (r) => r.files.map((f) => f.path);

test('a stack trace puts the file it names first, and its import next', () => {
  const r = build({
    problem:
      "TypeError: Cannot read properties of undefined (reading 'map')\n    at Cart (http://localhost:5173/src/pages/Cart.tsx?t=17:4:22)\n    at renderWithHooks (http://localhost:5173/node_modules/.vite/deps/chunk-X.js:11548:26)",
  });
  assert.equal(shown(r)[0], 'src/pages/Cart.tsx');
  assert.ok(shown(r).slice(0, 4).includes('src/hooks/useCart.ts'), shown(r).join());
  assert.match(r.files[0].why, /baris 4/);
});

test('folder names in the error do not pull in strangers, and reasons are real words', () => {
  const r = build({ problem: "TypeError: reading 'map'\n    at Cart (http://localhost:5173/src/pages/Cart.tsx:4:22)" });
  assert.ok(!shown(r).includes('src/pages/Login.tsx'), shown(r).join());
  assert.equal(r.files.find((f) => f.path === 'src/hooks/useCart.ts').why, 'dipakai oleh Cart.tsx');
  const about = build({ problem: 'uploading pages fails' }, { 'src/uploads.ts': 'export const uploading = 1;' });
  assert.equal(about.files[0].why, 'berisi "uploading"');
});

test('a file named by two folders with the same name is resolved by the longest path', () => {
  const extra = { 'admin/index.tsx': 'export const a = 1;', 'shop/index.tsx': 'export const b = 1;' };
  assert.equal(shown(build({ problem: 'Error in ./shop/index.tsx:1:2' }, extra))[0], 'shop/index.tsx');
});

test('a python traceback works', () => {
  const extra = { 'app/main.py': 'from app.db import get\n', 'app/db.py': 'def get():\n    raise KeyError\n' };
  const r = build({ problem: 'Traceback (most recent call last):\n  File "/home/me/warung/app/db.py", line 2, in get\nKeyError' }, extra);
  assert.equal(shown(r)[0], 'app/db.py');
});

test('a plain Indonesian description finds the English file', () => {
  assert.equal(shown(build({ problem: 'habis isi kata sandi nggak bisa masuk' }))[0], 'src/pages/Login.tsx');
  assert.deepEqual(shown(build({ problem: 'isi keranjang kosong terus' })).slice(0, 2).sort(), ['src/hooks/useCart.ts', 'src/pages/Cart.tsx']);
});

test('says so when nothing in the project matches', () => {
  assert.equal(build({ problem: 'zzzqqq' }).matched, false);
  assert.equal(build({ problem: 'keranjang kosong' }).matched, true);
});

test('secrets never reach the message, wherever they are', () => {
  const ghp = 'ghp_' + 'a1B2'.repeat(9);
  const jwt = 'eyJ' + 'hbGciOiJIUzI1NiJ9' + '.eyJ' + 'yb2xlIjoiYW5vbiJ9' + '.' + 'x7Kp'.repeat(8);
  const r = build(
    { problem: `login gagal token ${ghp}`, tried: `pakai ${ghp}` },
    { '.env': `VITE_SUPABASE_URL=https://rahasia.example\nDB_PASSWORD="hunter2"\n`, 'src/pages/Login.tsx': `const key = "${jwt}"; // login\nconst db = "postgres://admin:s3cretpw@host/db";\n` },
  );
  for (const s of [ghp, jwt, 'rahasia.example', 'hunter2', 's3cretpw']) assert.ok(!r.message.includes(s), s);
  assert.equal(r.secrets, 4);
  assert.match(r.message, /VITE_SUPABASE_URL/, 'names help the AI, values do not');
  assert.match(r.message, /DB_PASSWORD/);
});

test('the message stays inside the budget and shows the broken part of a huge file', () => {
  const huge = `${filler(4000)}\n  const total = hitungOngkir(kota);\n${filler(4000)}`;
  const r = build({ problem: 'ReferenceError: hitungOngkir is not defined\n  at src/ongkir.ts:4001:17', budget: 6000 }, { 'src/ongkir.ts': huge });
  assert.ok(r.tokens <= 6000, String(r.tokens));
  assert.match(r.message, /const total = hitungOngkir\(kota\)/);
  assert.equal(r.files[0].part, true);
  assert.match(r.message, /baris dilewati/);
});

test('a giant error text does not push out the code', () => {
  const r = build({ problem: 'src/pages/Cart.tsx:4:2 gagal\n' + 'log berulang '.repeat(20000), budget: 6000 });
  assert.ok(r.tokens <= 6000, String(r.tokens));
  assert.ok(shown(r).includes('src/pages/Cart.tsx'));
});

test('installed packages, build output, lock files and pictures are ignored', () => {
  for (const p of ['node_modules/react/index.js', 'a/dist/x.js', '.git/HEAD', 'package-lock.json', 'public/logo.png', '.next/a.js', 'x/__pycache__/a.pyc'])
    assert.equal(R.wanted(p, 100), false, p);
  for (const p of ['src/App.vue', 'supabase/migrations/1.sql', '.env', 'Dockerfile', 'app/build.gradle', 'src/build.ts']) assert.equal(R.wanted(p, 100), true, p);
  assert.equal(R.wanted('src/data.json', 5e6), false);
});

test('the whole upload folder name is dropped from paths', () => {
  assert.deepEqual(R.stripRoot(['warung/src/a.ts', 'warung/b.ts']), ['src/a.ts', 'b.ts']);
  assert.deepEqual(R.stripRoot(['src/a.ts', 'b.ts']), ['src/a.ts', 'b.ts']);
  assert.deepEqual(R.stripRoot(['src/a.ts']), ['src/a.ts']);
});

test('goals change what the AI is asked to do', () => {
  assert.match(build({ problem: 'x', tried: 'ganti useCart' }).message, /sudah dicoba[\s\S]*ganti useCart/i);
  assert.match(build({ goal: 'fitur', problem: 'tambah tombol hapus di keranjang' }).message, /ditambahkan/);
  const move = build({ goal: 'pindah', problem: 'lagi bikin halaman keranjang, tinggal tombol bayar' });
  assert.match(move.message, /lanjut/i);
  assert.match(move.message, /src\/pages\/About\.tsx/, 'the file list shows the whole project');
});

test('code that contains a fence cannot break out of its block', () => {
  const r = build({ problem: 'panduan.md rusak' }, { 'panduan.md': 'pakai\n```js\nx\n```\n' });
  assert.match(r.message, /````/);
});

test('reads a zip made by another program, including stored and packed files', async () => {
  const entry = (name, data, packed) => ({ name: Buffer.from(name), raw: Buffer.from(data), body: packed ? zlib.deflateRawSync(data) : Buffer.from(data), m: packed ? 8 : 0 });
  const list = [entry('warung/', ''), entry('warung/src/a.ts', 'export const satu = 1;'.repeat(50), true), entry('warung/ü.md', 'halo', false), entry('warung/node_modules/x.js', 'no', true)];
  const parts = [], central = [];
  let at = 0;
  for (const e of list) {
    const h = Buffer.alloc(30); h.writeUInt32LE(0x04034b50, 0); h.writeUInt16LE(0x800, 6); h.writeUInt16LE(e.m, 8); h.writeUInt32LE(e.body.length, 18); h.writeUInt32LE(e.raw.length, 22); h.writeUInt16LE(e.name.length, 26);
    const c = Buffer.alloc(46); c.writeUInt32LE(0x02014b50, 0); c.writeUInt16LE(0x800, 8); c.writeUInt16LE(e.m, 10); c.writeUInt32LE(e.body.length, 20); c.writeUInt32LE(e.raw.length, 24); c.writeUInt16LE(e.name.length, 28); c.writeUInt32LE(at, 42);
    parts.push(h, e.name, e.body); central.push(c, e.name); at += 30 + e.name.length + e.body.length;
  }
  const dir = Buffer.concat(central), end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0); end.writeUInt16LE(list.length, 10); end.writeUInt32LE(dir.length, 12); end.writeUInt32LE(at, 16);
  const zip = Buffer.concat([...parts, dir, end]);
  const out = await R.unzip(new Uint8Array(zip));
  assert.deepEqual(out.map((f) => f.path), ['src/a.ts', 'ü.md']);
  assert.equal(out[0].text.length, 22 * 50);
  await assert.rejects(R.unzip(new Uint8Array([1, 2, 3])), /zip/i);
});
