# Dokumentasi Video

`video/nyawit-review-semua-ujicoba-suara.mp4` — video uji coba Nyawit API
(78,8 detik, 1024×640) dengan narasi suara bahasa Indonesia, merekap
semua flow sesudah perbaikan menyeluruh yang menjadi fondasi bukti
bisnis ini:

1. Collections terbuka.
2. Dialog migrasi `.bru` dengan pilihan backup.
3. Laporan migrasi tampil sebagai dialog.
4. HTTP berhasil 200 OK.
5. Command palette terbuka.
6. WebSocket, SSE, dan gRPC.
7. Git dan Extensions.
8. Settings AI/MCP (MCP mati secara default, preset onboarding AI
   membangun frontend).
9. Jendela sempit tetap rapi.

Catatan jujur: jendela GPUI frontend bukti bisnis tidak terekam di video
ini karena tidak bisa dibuka di VM pengujian; bukti FE↔BE ada di
`LAPORAN.md` dan mode `--smoke` frontend.

`video/bukti-bisnis-pembangunan-pengetesan.mp4` — video pembangunan dan
pengetesan aplikasi bisnis ini (134 detik, 1024×640) dengan narasi suara
bahasa Indonesia:

1. Kontrak API dan collection OpenCollection YAML (12 request).
2. Backend Rust (axum): login, dashboard, employees, departments, attendance.
3. Frontend GPUI Rust terpisah: login, sidebar, dashboard, karyawan.
4. Collection dikemudikan lewat MCP Nyawit API: 51 tool, schema,
   codegen TypeScript, validate, request.send semua 200.
5. Pengetesan backend nyata: login salah 401, login benar dapat token,
   dashboard 10 karyawan/5 departemen/8 hadir/1 cuti, attendance 200.
6. Pengetesan frontend ke backend: `--smoke` login OK, SMOKE OK, exit 0.
7. Kesimpulan dan batas jujur (jendela GPUI belum terekam visual di VM,
   backend demo bukan produksi).
