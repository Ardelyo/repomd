# Bantu perbaiki error

Satu halaman buat orang yang bikin aplikasi pakai AI tapi bukan programmer. Masukkan folder atau `.zip` proyek, tempel errornya, lalu salin satu pesan siap kirim ke ChatGPT, Claude, atau Gemini.

Buka `index.html` di browser. Nggak perlu pasang apa-apa, dan isi proyek nggak dikirim ke mana-mana.

## Cara memilih file

1. File yang disebut di error, misalnya `src/pages/Cart.tsx:7`.
2. File yang isinya cocok dengan kata-kata di cerita. Kata Indonesia yang umum ikut dicari versi Inggrisnya, misalnya "keranjang" jadi `cart`.
3. File yang dipakai atau memakai file-file itu.

File panjang diambil bagian yang berhubungan saja. Isi `.env`, file kunci, dan rahasia yang formatnya dikenali dibuang.

## Seberapa sering tepat

Diukur dengan mengulang perbaikan bug asli. Alat ini cuma diberi satu kalimat judul perbaikannya dan keadaan proyek sebelum diperbaiki, lalu dicek apakah salah satu file yang akhirnya diperbaiki ikut di pesan ukuran Sedang.

| Repo | Kira-kira jumlah file | Bug | File yang benar ikut | Tanpa petunjuk |
|:---|---:|---:|---:|---:|
| excalidraw/excalidraw | 1.100 | 25 | 72% | 4% |
| umami-software/umami | 1.750 | 25 | 76% | 0% |
| mfts/papermark | 1.680 | 25 | 56% | 8% |
| karakeep-app/karakeep | 2.600 | 25 | 52% | 0% |
| documenso/documenso | 2.890 | 25 | 80% | 0% |
| formbricks/formbricks | 12.150 | 25 | 56% | 4% |
| **Semua** | | **150** | **65%** | **3%** |

Tiga repo pertama dipakai waktu menyetel, tiga terakhir baru dibuka sesudahnya (63%). Diukur 31 Desember 2026.

Yang perlu diingat: judulnya ditulis programmer dalam bahasa Inggris, bukan pemakai awam. Pesan error yang menyebut nama file belum diukur terpisah. Angka ini soal menemukan file, bukan soal AI berhasil memperbaiki bug.

```bash
node --test bantu/engine.test.js
git clone --no-checkout --depth 350 https://github.com/excalidraw/excalidraw
node bantu/evaluate.js excalidraw
```
