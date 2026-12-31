<p align="center"><a href="#coba"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/lukis/banner-diam.webp"><img align="top" width="100%" src="docs/lukis/banner.webp" alt="satu repo, satu file. repomd merangkum seisi repo jadi satu Markdown, siap ditempel ke AI."></picture></a><a href="#coba"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/lukis/cara-kerja-diam.webp"><img align="top" width="100%" src="docs/lukis/cara-kerja.webp" alt="Cara kerja repomd. 1, baca: kode, config, dan dokumen dibaca, isi .gitignore dilewati. 2, nilai: tiap berkas dapat skor dari peran, seberapa sering diimpor, dan padat logikanya. 3, padatin: yang penting paling lengkap, sisanya diringkas sampai muat di anggaran token. 4, tempel: jadi satu repo.md atau langsung ke clipboard."></picture></a></p>

<p align="center">
  <a href="#coba"><b>Coba</b></a> &nbsp;·&nbsp;
  <a href="#cara-memilih-isinya"><b>Cara memilih isinya</b></a> &nbsp;·&nbsp;
  <a href="#seberapa-ringkas"><b>Seberapa ringkas</b></a> &nbsp;·&nbsp;
  <a href="#in-english"><b>In English</b></a>
</p>

Mau tanya AI soal satu repo, tapi berkasnya ratusan? **repomd** merangkumnya jadi satu berkas Markdown yang muat di batas token pilihanmu. Berkas terpenting tampil paling lengkap, sisanya diringkas jadi kerangka. `.env`, berkas kunci, dan token yang formatnya dikenali nggak ikut.

## Coba

Butuh [Rust](https://rustup.rs). Buat repo di GitHub, butuh `git` juga.

```bash
git clone https://github.com/Ardelyo/repomd.git
cd repomd
cargo install --path cli
```

Lalu jalankan `repomd` di folder proyekmu, dan wizard-nya akan memandu. Atau langsung:

| Perintah | Hasilnya |
|:---|:---|
| `repomd .` | `repo.md` dari folder ini, maksimal 50.000 token |
| `repomd . -t 128k` | Sama, dengan anggaran 128.000 token |
| `repomd . --focus "login session"` | Berkas yang cocok tampil utuh dan paling atas |
| `repomd pallets/flask -p ultra` | Dari repo GitHub, versi paling ringkas |
| `repomd . --copy` | Langsung ke clipboard |
| `repomd inspect` | Lihat skor tiap berkas sebelum dirangkum |

<details>
<summary><b>Semua opsi</b></summary>
<br>

| Opsi | Gunanya |
|:---|:---|
| `-t, --tokens <ANGKA>` | Batas token seluruh hasil, misalnya `30000` atau `128k`. Bawaannya `50k` |
| `-p, --preset <NAMA>` | `light`, `medium`, `aggressive`, atau `ultra`. Tanpa ini, detailnya dipilih per berkas |
| `-f, --focus <KATA>` | Yang lagi kamu kerjakan |
| `-o, --output <BERKAS>` | Nama berkas hasil, bawaannya `repo.md`. Pakai `-` buat mencetak ke terminal |
| `--include-tests` | Ikutkan berkas tes. Bawaannya nggak ikut |
| `-c, --copy` | Salin hasil ke clipboard |
| `--dry-run` | Lihat ringkasannya tanpa menulis berkas |
| `-v, --verbose` | Tampilkan rincian tiap berkas |
| `-q, --quiet` | Diam, kecuali ada error |
| `--json` | Statistik dalam JSON, buat skrip |

</details>

## Lagi mentok karena error?

Buka [halaman bantu repomd](https://ardelyo.github.io/repomd/bantu/) di browser, tanpa pasang apa-apa. Masukkan folder proyekmu, tempel errornya, dan dapat satu pesan siap kirim ke AI yang isinya cuma file yang berhubungan.

## Cara memilih isinya

Tiap berkas dapat skor dari tiga hal:

| Bahan | Porsi | Yang dilihat |
|:---|:---:|:---|
| Peran | 50% | Titik masuk paling tinggi, lalu kode inti, config, dokumen, data, dan gaya |
| Sering diimpor | 35% | Makin banyak berkas lain yang memakainya, makin tinggi |
| Padat logika | 15% | Seberapa banyak logika di dalamnya |

Kalau semuanya muat di anggaran, isinya dibiarkan utuh. Kalau lebih:

1. **Mulai dari kerangka.** Semua berkas dibuat sependek mungkin dulu, supaya sebanyak mungkin tetap kelihatan.
2. **Tambah detail dari yang terpenting.** Sisa anggaran dipakai buat membuka tanda tangan fungsi, lalu isinya, mulai dari skor tertinggi.
3. **Lepas yang nggak muat.** Berkasnya dicatat di hasil, jadi AI tahu ada yang nggak ikut.

Batas token dicek di hasil akhirnya, jadi nggak akan kelewat. Strukturnya dibaca dengan tree-sitter untuk Rust, Python, JavaScript, TypeScript, Go, Java, PHP, Ruby, C, dan C++. Lockfile, hasil build, dan gambar nggak pernah ikut.

## Seberapa ringkas

Diukur dengan menjalankan `repomd` di delapan repo publik, tanpa batas token, lalu menghitung token di berkas yang benar-benar ditulisnya:

| Preset | Lebih kecil (median) | Yang tersisa |
|:---|:---:|:---|
| `light` | 1,0× | Semua kode utuh, cuma berkas data besar yang dipendekkan |
| `medium` | 1,4× | Fungsi pendek utuh, isi fungsi panjang dilipat |
| `aggressive` | 2,7× | Tanda tangan, tipe, dan komentar dokumentasi |
| `ultra` | 8,2× | Kerangka: satu baris per simbol, dengan nomor baris |

Di `ultra`, 82 sampai 100% nama fungsi dan tipe masih bisa ditemukan, tergantung reponya. Tabel per repo dan cara mengukurnya ada di [benchmarks/RESULTS.md](benchmarks/RESULTS.md), skripnya di [benchmarks/run.py](benchmarks/run.py). Angka 20× di README lama sudah ditarik karena nggak pernah diukur.

## Yang belum beres

- **Repo yang sangat besar belum tentu muat semua.** Dengan batas bawaan 50.000 token, ripgrep cuma tampil 102 dari 162 berkas. Naikkan `-t`, atau pakai `--focus`.
- **Wizard, clipboard, dan versi web belum dites ulang** di versi 1.7. Perintah lainnya diuji otomatis di Linux dan Windows.
- **Smart App Control di Windows 11 bisa memblokir** program yang baru di-compile sendiri, termasuk repomd.
- Belum ada di crates.io. Paket bernama `repomd` di sana milik orang lain, jadi pasangnya lewat `cargo install --path cli`.

## In English

**repomd packs a repository into one Markdown file that fits your token budget**, ready to paste into any AI chat. Each file gets a score from its role, how often it is imported and how much logic it holds. If everything fits, nothing is cut. If not, every file starts as an outline and the most important ones get their detail back first. `.env` files, key files and recognizable tokens are left out.

```bash
git clone https://github.com/Ardelyo/repomd.git
cd repomd
cargo install --path cli
repomd . -t 128k
```

Measured on eight public repositories, the `ultra` preset makes the output 8.2× smaller (median). The method and the table per repository are in [benchmarks/RESULTS.md](benchmarks/RESULTS.md). The wizard, the clipboard and the web version have not been retested in 1.7.

## Isi repo

`core/` mesinnya, `cli/` perintah `repomd`, `api/` dan `web/` versi web, `bantu/` halaman buat memperbaiki error, `extensions/github-action/` GitHub Action, dan `benchmarks/` pengukurnya.

Nemu yang janggal atau mau bantu? Buka [issue](https://github.com/Ardelyo/repomd/issues) atau kirim pull request. Lisensi [MIT](./LICENSE).

<p align="center"><a href="https://github.com/Ardelyo"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/lukis/penutup-diam.webp"><img align="top" width="100%" src="docs/lukis/penutup.webp" alt="masih ada lagi. Repo Ardellio lainnya ada di bawah."></picture></a></p>

- [**Trido**](https://github.com/Ardelyo/trido): teach out loud. Papan tulis AI yang jalan pakai suara.
- [**OurCreativity**](https://github.com/Ardelyo/ourcreativity): bikin bareng. Komunitas kreator dan developer muda.
- [**Hidro**](https://github.com/Ardelyo/hidro-web): ngomong aja. Asisten suara buat laptop Windows.
- [**KursorIn**](https://github.com/Ardelyo/kursorin2): mouse pensiun. Kursor yang jalan pakai kepala, mata, dan tangan.
- [**Halio**](https://github.com/Ardelyo/halio): eh, cek dulu. Teman cek pesan buat keluarga.

<sub>Gambarnya dilukis pakai kode Python, dibantu AI. Foto arsip: lantai bursa oleh Thomas J. O'Halloran (1963), Library of Congress; rumput oleh Alfred Stieglitz, Art Institute of Chicago.</sub>
