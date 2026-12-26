# Bukti: AI membangun aplikasi bisnis FE/BE terpisah dengan Nyawit API + MCP

Tanggal: 27 Desember 2026. Semua dibangun dan diuji di VM Muse.

## Yang dibangun

1. **Backend Rust** (`backend/`, axum + tokio + serde, 523 baris): login
   (`admin@nyawit.local` / `admin123`), `GET /api/me`, dashboard, employees
   CRUD + search (seed 10 karyawan, 5 departemen), departments, attendance
   list + check-in, `/health`, Bearer auth (401 tanpa token), CORS.
2. **Collection Nyawit API** (`nyawit-collection/`, OpenCollection YAML):
   12 request dalam folder auth/dashboard/employees/departments/attendance/
   health, environment `Local` (`base_url`, `token`), contoh response di
   tiap request.
3. **Frontend GPUI Rust terpisah** (`frontend/`, gpui 0.3, 1.011 baris):
   layar Login (email/password bisa diedit), sidebar Dashboard / Employees /
   Departments / Attendance / Logout, kartu statistik + aktivitas,
   tabel karyawan + Tambah Karyawan (POST) + hapus per baris (DELETE),
   daftar departemen, absensi + tombol check-in. Mode `--smoke` headless.

## Bukti MCP Nyawit API benar-benar dipakai

`bukti-mcp.py` berbicara JSON-RPC stdio ke `nyawit-cli mcp --headless`
(state dir sementara seolah manusia menyalakan MCP dan mencentang
collection ini). Hasil nyata:

1. `initialize` → server `nyawit-api` versi 0.12.0.
2. `tools/list` → 51 tool (tool UI disembunyikan di headless).
3. `prompts/list` → 4 prompt, termasuk `build-frontend-from-collection`;
   `prompts/get` dengan framework "GPUI (Rust)" berhasil.
4. `collection.list_allowed` → hanya collection ini yang terlihat.
5. `collection.tree` → seluruh folder/request terbaca.
6. `collection.schema` → skema terinferensi dari examples (mis. attendance
   `data[].{employee_id:integer, name, date:format date, status}`).
7. `collection.codegen_typescript` → klien TypeScript bertipe 7.495 byte,
   tersimpan di `generated-client.ts`.
8. `collection.validate` → valid, 12 request, 0 error, 0 warning.
9. `request.send auth/Login` → 200, token diterima; token itu dipakai
   `request.send` dashboard, employees, departments, attendance → semua 200.
10. Transcript lengkap: `bukti-mcp-transcript.json`.

## Bukti FE mengonsumsi BE asli

Backend dijalankan, lalu `frontend --smoke`:
login OK sebagai Admin Nyawit, dashboard 10 karyawan / 5 departemen /
8 hadir / 1 cuti / payroll Rp 140.500.000, employees 10 orang terdaftar.
Exit 0, "SMOKE OK". Backend juga terbukti via curl: health 200, login
salah 401, tanpa Bearer 401, CRUD employees 201/200/200, search,
departments, attendance check-in 201, CORS preflight 204.

## Cara menjalankan

```bash
cd backend && cargo run            # http://127.0.0.1:8790
cd frontend && cargo run           # jendela GPUI
cd frontend && cargo run -- --smoke
python3 bukti-mcp.py               # bukti MCP (backend harus jalan)
```

Collection dibuka di Nyawit API dari folder `nyawit-collection/`;
centang di Settings > AI/MCP untuk dipakai agent.

## Batas jujur

1. Jendela GPUI tidak bisa dibuka di VM/Xvfb ini ("Failed to create
   surface"), jadi tidak ada screenshot GUI yang jujur dari sini; vonis
   visual frontend menunggu Windows Tuan. Yang terbukti di sini: build
   GPUI lulus dan logika FE↔BE lewat `--smoke`.
2. Backend demo: token statis, in-memory (data hilang saat restart),
   password tanpa hashing — bukan produksi.
3. Urutan kerja bukti ini: kontrak API ditetapkan dulu, backend +
   collection dan frontend dibangun paralel dari kontrak yang sama, lalu
   collection dipakai lewat MCP (schema/codegen/send) dan FE diuji ke BE
   asli. Jadi yang terbukti: rantai collection → MCP → schema/codegen/send
   dan FE/BE terpisah bekerja; belum terbukti agent eksternal (mis. Claude
   Code/OpenCode) mengemudikan MCP ini dari nol tanpa bantuan.
