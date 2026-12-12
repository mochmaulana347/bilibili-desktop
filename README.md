# BilibiliTV — aplikasi desktop ringan (Tauri via Pake)

Wrapper desktop tidak resmi untuk https://www.bilibili.tv/id/ , dibungkus
pakai Pake (https://github.com/tw93/Pake): Rust + Tauri + WebView2 bawaan
Windows, bukan Electron, jadi installernya cuma beberapa MB.

Ini BUKAN aplikasi resmi Bilibili. Semua konten, akun, dan layanan tetap
punya Bilibili; aplikasi ini hanya membuka situsnya dalam jendela desktop.

## Cara install

1. Unduh `BilibiliTV.msi` dari artifact GitHub Actions repo ini
   (tab Actions -> run terbaru -> artifact `BilibiliTV-windows`),
   atau file yang dikirim asisten.
2. Klik dua kali file .msi, ikuti installer sampai selesai.
3. Windows SmartScreen mungkin protes karena installer tidak ditandatangani
   sertifikat berbayar — ini wajar untuk aplikasi buatan sendiri.
   Klik "More info" -> "Run anyway" bila yakin sumbernya dari repo ini.
4. Buka aplikasi BilibiliTV dari Start Menu / desktop.

## Login

Login akun Bilibili dilakukan di dalam aplikasinya, sama seperti di browser.
Cookie tersimpan di profil WebView aplikasi ini, terpisah dari browser
biasamu — jadi login di sini tidak mengubah login di Chrome/Edge.

## Build sendiri

Workflow `.github/workflows/build-bilibili.yml` membangun installer Windows
di GitHub Actions: tab Actions -> "Build BilibiliTV (Pake, Windows)" ->
Run workflow -> unduh artifact `BilibiliTV-windows`.

Build lokal di Windows butuh Node.js, Rust (MSVC), dan VS Build Tools:

```powershell
npm install -g pake-cli
pake https://www.bilibili.tv/id/ --name BilibiliTV --width 1280 --height 800 --maximize --wasm
```
