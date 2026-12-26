# Bukti Bisnis Nyawit

Bukti AI membangun aplikasi bisnis dengan frontend dan backend terpisah,
dikemudikan lewat collection **Nyawit API** dan MCP-nya: collection menjadi
sumber kebenaran API, MCP membaca skema dan menghasilkan klien, lalu
frontend mengonsumsi backend asli.

## Isi repo

1. `backend/` — backend Rust (axum + tokio + serde): login, dashboard,
   employees CRUD + search, departments, attendance + check-in, Bearer
   auth, CORS, port 8790.
2. `frontend/` — frontend GPUI Rust terpisah: layar Login, sidebar
   Dashboard / Karyawan / Departemen / Kehadiran / Keluar, kartu statistik,
   tabel karyawan (tambah + hapus), daftar departemen, absensi + check-in.
3. `nyawit-collection/` — collection Nyawit API (OpenCollection YAML),
   12 request dengan contoh response dan environment `Local`.
4. `bukti-mcp.py` — skrip bukti MCP: berbicara JSON-RPC ke
   `nyawit-cli mcp --headless`, mengambil prompt
   `build-frontend-from-collection`, membaca tree dan skema, menghasilkan
   klien TypeScript, memvalidasi collection, dan mengirim request asli.
5. `bukti-mcp-transcript.json` — transcript lengkap sesi MCP tersebut.
6. `generated-client.ts` — klien TypeScript bertipe hasil
   `collection.codegen_typescript`.
7. `docs/LAPORAN.md` — laporan lengkap: yang dibangun, bukti MCP, bukti
   FE↔BE, dan batas jujurnya.
8. `docs/video/` — dokumentasi video uji coba Nyawit API dengan narasi
   suara (lihat `docs/VIDEO.md`).

## Cara menjalankan

```bash
cd backend && cargo run            # http://127.0.0.1:8790
cd frontend && cargo run           # jendela GPUI
cd frontend && cargo run -- --smoke
python3 bukti-mcp.py               # bukti MCP (backend harus jalan)
```

Login demo: `admin@nyawit.local` / `admin123`.

Collection dibuka di Nyawit API dari folder `nyawit-collection/`;
centang di Settings > AI/MCP agar bisa dipakai agent.

## Batas jujur

1. Backend demo: token statis, data in-memory, password tanpa hashing —
   bukan produksi.
2. Jendela GPUI belum terbukti visual di mesin pengembang; yang terbukti
   build lulus dan logika FE↔BE lewat mode `--smoke`.
3. Urutan bukti ini: kontrak API ditetapkan dulu, backend + collection
   dan frontend dibangun dari kontrak yang sama, lalu collection dipakai
   lewat MCP. Agent eksternal mengemudikan MCP dari nol tanpa bantuan
   belum terbukti.
