# Bukti Bisnis Nyawit — Backend

Backend demo aplikasi bisnis (HR sederhana) dalam Rust: axum + tokio + serde.
Store in-memory (data seed 10 karyawan Indonesia, 5 departemen, absensi hari
ini); data hilang saat server restart. CORS longgar (`*`) untuk demo lokal.

## Menjalankan

```sh
cargo run            # atau: PORT=8790 cargo run
```

Server mendengarkan `http://127.0.0.1:8790` (port dari env `PORT`, default 8790).

## Kredensial demo

- Email: `admin@nyawit.local`
- Password: `admin123`

Login mengembalikan `{token, user}`; kirim token sebagai
`Authorization: Bearer <token>` ke semua `/api/*` selain login.
Tanpa Bearer → `401 {error}`.

## Endpoint

| Method | Path | Keterangan |
|---|---|---|
| GET | `/health` | `{status:"ok"}` (tanpa auth) |
| POST | `/api/auth/login` | `{email,password}` → `{token,user}`; salah → 401 |
| GET | `/api/me` | user saat ini |
| GET | `/api/dashboard` | total karyawan/departemen, hadir hari ini, cuti, payroll bulanan (IDR), aktivitas terbaru |
| GET | `/api/employees?search=` | daftar karyawan, `search` opsional (nama/email/jabatan/departemen) |
| POST | `/api/employees` | buat karyawan → 201 |
| PUT | `/api/employees/:id` | ubah karyawan (field parsial diterima) |
| DELETE | `/api/employees/:id` | hapus karyawan → `{ok:true,id}` |
| GET | `/api/departments` | departemen + headcount + budget IDR |
| GET | `/api/attendance` | absensi |
| POST | `/api/attendance/checkin` | `{employee_id}` → 201 |

Collection Nyawit API (OpenCollection YAML) ada di `../nyawit-collection/`:
pilih environment **Local**, jalankan **auth/Login**, paste `token` dari
response ke variabel `token` di environment, lalu jalankan request lain.

Catatan batas: ini bukti/demo — token statis, tanpa database, tanpa hashing
password, jangan dipakai produksi.
