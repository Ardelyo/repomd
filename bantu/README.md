# Bantu perbaiki error

Satu halaman buat orang yang bikin aplikasi pakai AI tapi bukan programmer. Masukkan folder atau `.zip` proyek, tempel errornya, lalu salin satu pesan siap kirim ke ChatGPT, Claude, atau Gemini.

Buka `index.html` di browser. Nggak perlu pasang apa-apa, dan isi proyek nggak dikirim ke mana-mana.

## Cara kerjanya

1. File yang disebut di error, misalnya `src/pages/Cart.tsx:7`, langsung diambil.
2. Kata-kata di cerita dicocokkan dengan isi proyek. Kata Indonesia dicari versi Inggrisnya, misalnya "undangannya" jadi `invite`.
3. File yang dipakai atau memakai file-file itu ikut diambil.
4. Daftar file proyek ikut dikirim, supaya AI bisa meminta file yang belum ada. Tempel jawabannya di langkah 4, dan file yang diminta disiapkan.

Isi `.env`, file kunci, dan rahasia yang formatnya dikenali dibuang.

## Seberapa sering file yang tepat ketemu

Diukur dengan mengulang perbaikan bug asli. Judul perbaikannya ditulis ulang oleh Gemini 3.5 Flash-Lite jadi keluhan orang awam berbahasa Indonesia ([keluhan.json](keluhan.json)). Alat ini cuma diberi keluhan itu dan keadaan proyek sebelum diperbaiki, dengan pesan ukuran Sedang.

- **Isinya ikut:** isi salah satu file yang akhirnya diperbaiki ada di pesan pertama.
- **Isi atau namanya ikut:** termasuk kalau cuma namanya yang ada di daftar, jadi AI bisa memintanya.

| Repo | File | Bug | Isinya ikut | Isi atau namanya ikut |
|:---|---:|---:|---:|---:|
| excalidraw/excalidraw | 1.090 | 25 | 52% | 96% |
| umami-software/umami | 1.740 | 25 | 36% | 96% |
| mfts/papermark | 1.680 | 25 | 12% | 96% |
| karakeep-app/karakeep | 2.570 | 25 | 36% | 100% |
| documenso/documenso | 2.800 | 11 | 55% | 91% |
| formbricks/formbricks | 12.110 | 25 | 24% | 68% |
| **Semua** | | **136** | **34%** | **91%** |

Dengan judul aslinya yang berbahasa Inggris, angkanya 60% dan 97% dari 150 bug. Tiga repo pertama dipakai waktu menyetel, tiga terakhir tidak. Diukur 31 Desember 2026.

## Apakah jawaban AI jadi lebih baik

18 bug asli dari enam repo di atas, ditanyakan ke dua model di Vertex AI. Jawabannya dinilai Gemini Helium terhadap perbaikan aslinya, tanpa tahu jawaban itu dari cara yang mana. Pesan lanjutan dikirim paling banyak tiga kali selama AI masih minta file.

| Model | Cara | Benar | Sebagian benar | Minta info lagi | Salah |
|:---|:---|---:|---:|---:|---:|
| Gemini Helium | cuma keluhannya | 0 | 2 | 5 | 11 |
| Gemini Helium | pakai halaman ini | 1 | 6 | 4 | 7 |
| Gemini 3.5 Flash-Lite | cuma keluhannya | 0 | 0 | 0 | 18 |
| Gemini 3.5 Flash-Lite | pakai halaman ini | 1 | 2 | 0 | 15 |

Dengan Helium, isi file yang benar akhirnya terlihat di 17 dari 18 bug. Jadi file biasanya ketemu, tapi memperbaiki bug di proyek sebesar ini dari satu keluhan pendek tetap sulit. Satu jawaban Helium yang dihitung salah ternyata kosong. Permintaan nomor baris baru didukung sesudah tes ini, jadi belum ikut terukur.

## Yang belum diukur

- Pesan error yang menyebut nama file. Itu kasus yang paling mudah buat alat ini.
- Proyek kecil buatan pemula. Semua repo di atas punya lebih dari 1.000 file.
- Keluhan yang benar-benar ditulis orang awam. Yang dipakai di sini tulisan AI.

## Mengulang pengukurannya

```bash
node --test bantu/engine.test.js
git clone --no-checkout --depth 350 https://github.com/excalidraw/excalidraw
COMPLAINTS=bantu/keluhan.json node bantu/evaluate.js excalidraw
VERTEX_PROJECT=proyek-google-cloud-mu node bantu/ai-test.js hasil.json excalidraw   # berbayar
```
