<p align="center"><a href="#coba"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/lukis/banner-diam.webp"><img align="top" width="100%" src="docs/lukis/banner.webp" alt="satu repo, satu file. repomd merangkum seisi repo jadi satu Markdown, siap ditempel ke AI."></picture></a><a href="#coba"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/lukis/cara-kerja-diam.webp"><img align="top" width="100%" src="docs/lukis/cara-kerja.webp" alt="Cara kerja repomd. 1, baca: kode, config, dan dokumen dibaca, isi .gitignore dilewati. 2, nilai: tiap berkas dapat skor dari peran, seberapa sering diimpor, isi logika, dan umurnya. 3, padatin: skor terendah diringkas duluan sampai muat di anggaran token. 4, tempel: jadi satu repo.md atau langsung ke clipboard."></picture></a></p>

<p align="center">
  <a href="#coba"><b>Coba</b></a> &nbsp;·&nbsp;
  <a href="#cara-memilih-isinya"><b>Cara memilih isinya</b></a> &nbsp;·&nbsp;
  <a href="#yang-belum-beres"><b>Yang belum beres</b></a> &nbsp;·&nbsp;
  <a href="#in-english"><b>In English</b></a>
</p>

Mau tanya AI soal satu repo, tapi berkasnya ratusan? **repomd** merangkumnya jadi satu berkas Markdown yang muat di batas token pilihanmu. Berkas yang penting dibiarkan utuh selama masih muat, dan yang kurang penting diringkas duluan.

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
| `repomd generate` | `repo.md` dari folder ini, maksimal 50.000 token |
| `repomd generate -t 100000` | Sama, dengan anggaran 100.000 token |
| `repomd generate https://github.com/Ardelyo/repomd` | Dari repo GitHub, tanpa clone manual |
| `repomd generate --copy` | Langsung ke clipboard |
| `repomd inspect` | Lihat skor tiap berkas sebelum dirangkum |

<details>
<summary><b>Semua opsi</b></summary>
<br>

| Opsi | Gunanya |
|:---|:---|
| `-t, --tokens <ANGKA>` | Batas token, bawaannya 50.000. Ini yang menentukan seberapa ringkas hasilnya |
| `-o, --output <BERKAS>` | Nama berkas hasil, bawaannya `repo.md` |
| `-c, --copy` | Salin hasil ke clipboard |
| `--dry-run` | Lihat hasilnya tanpa menulis berkas |
| `-v, --verbose` | Tampilkan rincian tiap berkas |
| `-q, --quiet` | Tanpa tampilan apa pun |
| `--json` | Ringkasan dalam JSON, buat skrip |

</details>

## Cara memilih isinya

Tiap berkas dapat **Context Priority Score**, angka 0 sampai 1 dari empat hal:

| Bahan | Porsi | Yang dilihat |
|:---|:---:|:---|
| Peran | 40% | Kode inti paling tinggi, lalu titik masuk, tipe, dokumen, config, tes, data, dan gaya |
| Sering diimpor | 30% | Makin banyak berkas lain yang memakainya, makin tinggi |
| Isi logika | 20% | Kepadatan `if`, `fn`, `class`, dan sejenisnya |
| Umur | 10% | Yang baru diubah dianggap lebih relevan |

Kalau totalnya masih muat di anggaran, isinya dibiarkan utuh. Kalau lebih, repomd mulai dari skor terendah dan meringkasnya bertahap:

1. **Rapikan.** Baris kosong yang berlebihan dibuang.
2. **Tinggal kerangka.** Tersisa tanda tangan fungsi, struct, dan class. Untuk Rust, Python, JavaScript, dan Go, strukturnya dibaca dengan tree-sitter.
3. **Lepas.** Kalau masih belum muat, berkas dengan skor terendah dikeluarkan dan dicatat di hasilnya.

Lockfile, hasil build, dan gambar nggak pernah ikut. README proyekmu paling banter diringkas ringan.

## Yang belum beres

- **TypeScript, Go, Java, dan PHP masih terlewat.** Berkas `.ts`, `.tsx`, `.go`, `.java`, dan `.php` dikira bukan teks, jadi nggak ikut terbaca. Rust, Python, dan JavaScript aman.
- **Opsi `--preset` belum berpengaruh.** Pilihan `light` sampai `ultra` sudah ada, tapi yang menentukan hasilnya baru anggaran token (`-t`).
- **Belum ada angka benchmark yang sah.** Rasio 20× di README lama kutarik, karena skripnya menghitung dari target, bukan dari hasil rangkuman sungguhan. Angka baru menyusul setelah diukur ulang.
- Belum ada di crates.io. Paket bernama `repomd` di sana milik orang lain, jadi pasangnya lewat `cargo install --path cli`.

## In English

**repomd packs a repository into one Markdown file that fits your token budget**, ready to paste into any AI chat. Each file gets a priority score from its role, how often it is imported, how much logic it holds and how recently it changed. If everything fits, nothing is touched. If not, the lowest scores are reduced to signatures first, then dropped.

```bash
git clone https://github.com/Ardelyo/repomd.git
cd repomd
cargo install --path cli
repomd generate -t 100000
```

Known gaps: `.ts`, `.tsx`, `.go`, `.java` and `.php` files are skipped for now, `--preset` has no effect yet, and the old 20× benchmark was withdrawn because it was computed from targets, not measured.

## Isi repo

`core/` mesinnya, `cli/` perintah `repomd`, `api/` dan `web/` versi web, `extensions/github-action/` rancangan GitHub Action.

Nemu yang janggal atau mau bantu? Buka [issue](https://github.com/Ardelyo/repomd/issues) atau kirim pull request. Lisensi [MIT](./LICENSE).

<p align="center"><a href="https://github.com/Ardelyo"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/lukis/penutup-diam.webp"><img align="top" width="100%" src="docs/lukis/penutup.webp" alt="masih ada lagi. Repo Ardellio lainnya ada di bawah."></picture></a></p>

- [**Trido**](https://github.com/Ardelyo/trido): teach out loud. Papan tulis AI yang jalan pakai suara.
- [**OurCreativity**](https://github.com/Ardelyo/ourcreativity): bikin bareng. Komunitas kreator dan developer muda.
- [**Hidro**](https://github.com/Ardelyo/hidro-web): ngomong aja. Asisten suara buat laptop Windows.
- [**KursorIn**](https://github.com/Ardelyo/kursorin2): mouse pensiun. Kursor yang jalan pakai kepala, mata, dan tangan.
- [**Halio**](https://github.com/Ardelyo/halio): eh, cek dulu. Teman cek pesan buat keluarga.

<sub>Gambarnya dilukis pakai kode Python, dibantu AI. Foto arsip: lantai bursa oleh Thomas J. O'Halloran (1963), Library of Congress; rumput oleh Alfred Stieglitz, Art Institute of Chicago.</sub>
