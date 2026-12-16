# BilibiliTV — aplikasi desktop ringan (Tauri)

Wrapper desktop tidak resmi untuk https://www.bilibili.tv/id/ , Rust + Tauri +
WebView2 bawaan Windows, bukan Electron.

v1.0.1 — perbaikan suara saja: WebView2 diberi argumen
`--autoplay-policy=no-user-gesture-required` (plus daftar `--disable-features`
bawaan wry yang harus ditulis ulang karena argumen kustom menimpa default),
dan unmute satu kali per elemen video untuk 60 detik pertama, untuk berjaga
kalau player menyimpan status muted dari profil versi sebelumnya.

Build: GitHub Actions workflow `build-bilibili.yml` menghasilkan artifact
`BilibiliTV-windows` berisi installer .msi.
