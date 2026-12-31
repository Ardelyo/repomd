<div align="center">

<h1>repomd</h1>

<p>
  <strong>Repositori apa pun. Satu perintah. Konteks sempurna.</strong><br/>
  <em>Any repository. One command. Perfect context.</em>
</p>

[![Crates.io](https://img.shields.io/crates/v/repomd?style=flat-square&color=86efac)](https://crates.io/crates/repomd)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](./LICENSE)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg?style=flat-square)](./CONTRIBUTING.md)
[![Security Policy](https://img.shields.io/badge/security-policy-red?style=flat-square)](./SECURITY.md)
[![Code of Conduct](https://img.shields.io/badge/code%20of-conduct-purple?style=flat-square)](./CODE_OF_CONDUCT.md)
[![Build Status](https://img.shields.io/github/actions/workflow/status/ardelyo/repomd/ci.yml?style=flat-square)](https://github.com/ardelyo/repomd/actions)
[![Made in Indonesia](https://img.shields.io/badge/Made%20in-Indonesia-cc0001?style=flat-square)](https://github.com/ardelyo)
[![Supported by OurCreativity](https://img.shields.io/badge/Supported%20by-OurCreativity%20Organization-f97316?style=flat-square)](https://ourcreativty.org)

<br/>

[Tentang · About](#tentang--about) &nbsp;·&nbsp;
[Mulai Cepat · Quick Start](#mulai-cepat--quick-start) &nbsp;·&nbsp;
[Penggunaan · Usage](#penggunaan--usage) &nbsp;·&nbsp;
[Cara Kerja · How It Works](#cara-kerja--how-it-works) &nbsp;·&nbsp;
[Benchmark](#benchmark) &nbsp;·&nbsp;
[Berkontribusi · Contribute](./CONTRIBUTING.md)

</div>

---

## Tentang · About

`repomd` mengubah seluruh isi repositori — baik lokal maupun remote — menjadi satu file Markdown yang dioptimalkan untuk token. Alat ini menilai kepentingan setiap file, mengompres konten secara semantik sesuai dengan tekanan token yang tersedia, lalu mengemas hasilnya menjadi konteks repositori yang siap ditempel ke antarmuka model bahasa besar mana pun.

> `repomd` transforms an entire codebase — local or remote — into a single token-optimized Markdown file. It evaluates file importance, applies semantic compression under token pressure, and assembles repository context ready to be pasted directly into ChatGPT, Claude, or Gemini.

---

## Fitur Utama · Key Features

- **Penilaian File Cerdas** — File diurutkan dari perannya, berapa banyak file lain yang meng-import-nya, dan seberapa padat logikanya.
- **Mode Fokus** — `--focus "login session"` menampilkan file yang cocok secara utuh, sisanya cukup signature.
- **Aman Ditempel** — `.env`, file kunci, dan token yang formatnya dikenali tidak ikut masuk ke output.
- **Kompresi Semantik** — Bukan pemotongan acak. Isi fungsi yang panjang dilipat menjadi catatan seperti `{ … 42 lines; calls loadUser }`, sedangkan signature-nya tetap ada. Memakai tree-sitter untuk Rust, Python, JavaScript, TypeScript, Go, Java, PHP, Ruby, C, dan C++.
- **Lokal & Remote** — Bekerja langsung pada direktori lokal maupun URL GitHub, tanpa perlu clone manual.
- **Empat Level Preset** — Dari `light` hingga `ultra`. Tanpa `-p`, detail dipilih per file: file terpenting paling lengkap, sisanya diringkas supaya muat.
- **Anggaran Token Pasti** — Batas `-t` berlaku untuk seluruh output dan dicek pada hasil akhirnya. Kalau tidak muat, file yang kurang penting diringkas lebih dulu.
- **Siap CI/CD** — Output format JSON tersedia untuk integrasi dengan pipeline otomatis.

---

## Mulai Cepat · Quick Start

**Prasyarat · Requirement:** Pastikan Rust sudah terpasang. Dapatkan di [rustup.rs](https://rustup.rs).

```bash
# Pasang secara global via Cargo
# Install globally via Cargo
cargo install --path cli

# Jalankan wizard interaktif
# Run the interactive wizard
repomd
```

---

## Penggunaan · Usage

### Wizard Interaktif · Interactive Wizard

Cara termudah untuk memulai. Jalankan `repomd` tanpa argumen untuk membuka wizard yang memandu seluruh proses konfigurasi secara bertahap.

```bash
repomd
```

Wizard akan meminta input berikut secara berurutan:

| Parameter | Keterangan · Description | Contoh · Example |
|:---|:---|:---|
| **Sumber · Source** | Direktori lokal atau URL GitHub | `.` atau `https://github.com/user/repo` |
| **Preset** | Tingkat kompresi yang diinginkan | `light`, `medium`, `aggressive`, `ultra` |
| **Anggaran · Budget** | Batas maksimum token untuk LLM | `50000`, `128000`, `200000` |
| **Keluaran · Output** | Tujuan hasil akhir | `repo.md` atau clipboard |

---

### Buat dari Direktori Lokal · Generate from Local Directory

Menghasilkan `repo.md` dari direktori aktif dengan batas 50 ribu token.

```bash
repomd .
```

Sedang mengerjakan satu bagian saja? Sebutkan, supaya file yang cocok tampil utuh.

```bash
repomd . --focus "login session"
```

---

### Buat dari URL GitHub · Generate from a GitHub URL

Tidak perlu clone manual. Tempel URL langsung — `repomd` akan melakukan clone sementara ke direktori temporer, mengekstrak konteks, lalu membersihkan hasilnya secara otomatis.

```bash
repomd pallets/flask -p ultra
repomd https://github.com/pallets/flask -t 100k
```

---

### Salin Langsung ke Clipboard · Copy to Clipboard

Lewati pembuatan file dan salin hasil langsung ke clipboard sistem.

```bash
repomd . --copy
```

---

### Inspeksi Prioritas File · Inspect File Scoring

Lihat bagaimana `repomd` menilai dan mengurutkan file sebelum proses dimulai.

```bash
repomd inspect
```

Perintah ini menampilkan skor, peran, dan jumlah pemakai setiap file, serta daftar file yang tidak ikut beserta alasannya.

---

## Parameter · Flags

| Flag | Keterangan · Description |
|:---|:---|
| `-t, --tokens <NUM>` | Batas token seluruh output, misalnya `30000` atau `128k` (default: `50k`) |
| `-p, --preset <STR>` | `light` · `medium` · `aggressive` · `ultra` (default: dipilih per file, sedetail yang muat) |
| `-f, --focus <KATA>` | Yang sedang dikerjakan; file yang cocok tampil utuh dan paling atas |
| `-o, --output <FILE>` | File tujuan, atau `-` untuk standard output (default: `repo.md`) |
| `--include-tests` | Ikutkan file tes (default: tidak ikut) |
| `--dry-run` | Pratinjau hasil tanpa menulis file apapun ke disk |
| `--copy` | Salin hasil langsung ke clipboard |
| `-v, --verbose` | Tampilkan statistik kompresi tiap file di dashboard |
| `-q, --quiet` | Sembunyikan spinner dan output dashboard |
| `--json` | Keluarkan statistik generasi dalam format JSON untuk CI/CD |

---

## Cara Kerja · How It Works

`repomd` memproses repositori melalui empat tahap pipeline secara berurutan:

```
Repositori · Repository
        │
        ▼
  [1] Penemuan · Discovery
        Memindai seluruh direktori secara rekursif.
        Menghormati .gitignore secara native.
        │
        ▼
  [2] Penilaian · Scoring
        Setiap file diberi skor 0 sampai 100.
        Peran + jumlah import + kepadatan logika
        │
        ▼
  [3] Kompresi · Compression
        Kompresi semantik diterapkan sesuai preset.
        Light → Medium → Aggressive → Ultra
        │
        ▼
  [4] Perakitan · Assembly
        Tingkat detail tiap file dipilih supaya
        seluruh output muat dalam batas token.
        │
        ▼
  repo.md  /  Clipboard
```

### Level Kompresi · Compression Levels

| Preset | Lebih kecil (median) | Yang Dipertahankan · What Is Kept |
|:---|:---:|:---|
| `light` | @LIGHT@ | Semua kode, hanya baris kosong berlebih yang dihapus |
| `medium` | @MEDIUM@ | Fungsi pendek utuh, isi fungsi panjang dilipat |
| `aggressive` | @AGGRESSIVE@ | Signature, tipe, dan komentar dokumentasi |
| `ultra` | @ULTRA@ | Kerangka: satu baris per simbol, dengan nomor baris |

---

## Benchmark

Angka di atas adalah median dari delapan repositori publik, diukur dengan menjalankan binary `repomd` dan menghitung token di file yang benar-benar ditulisnya. Tabel per repositori dan metodenya ada di [`benchmarks/RESULTS.md`](./benchmarks/RESULTS.md); skripnya di [`benchmarks/run.py`](./benchmarks/run.py).

---

## Kontribusi · Contributing

Kontribusi, laporan masalah, dan permintaan fitur sangat disambut baik. Silakan buka [issue](https://github.com/ardelyo/repomd/issues) atau ajukan pull request. Pastikan setiap perubahan disertai pengujian yang relevan.

---

## Lisensi · License

Didistribusikan di bawah Lisensi MIT. Lihat [`LICENSE`](./LICENSE) untuk informasi lebih lanjut.

---

<div align="center">

Dibuat oleh **Ardelyo** &nbsp;·&nbsp; Indonesia 🇮🇩
<br/>
Didukung oleh **OurCreativity Organization**

</div>