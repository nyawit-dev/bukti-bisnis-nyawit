# Frontend Nyawit Bisnis (GPUI)

Frontend desktop Rust + GPUI 0.3 untuk bukti aplikasi bisnis Nyawit.
Mengonsumsi backend di `http://127.0.0.1:8790` (ganti lewat env
`BUKTI_API_BASE`). HTTP client manual di atas `std::net::TcpStream`
(HTTP/1.1) — tanpa reqwest/async; panggilan blocking singkat saat klik
(backend localhost).

## Fitur

- Layar Login (demo `admin@nyawit.local` / `admin123` terisi, bisa
  diketik/diedit: klik kolom, Tab berpindah, Enter masuk, Ctrl+V tempel),
  pesan error bila gagal.
- Sidebar: Dashboard, Karyawan, Departemen, Kehadiran, Keluar.
- Dashboard: kartu statistik (total karyawan, departemen, hadir hari ini,
  cuti, payroll bulanan) + aktivitas terakhir.
- Karyawan: tabel + tombol Tambah Karyawan (POST) + Hapus per baris (DELETE).
- Departemen: daftar nama, jumlah karyawan, anggaran.
- Kehadiran: daftar + tombol Check-in karyawan pertama.
- Tema gelap hijau hutan, teks Bahasa Indonesia.

## Cara jalan

Backend harus berjalan dulu di `127.0.0.1:8790`, lalu:

```sh
export RUSTUP_HOME=~/workspace/.rustup CARGO_HOME=~/workspace/.cargo PATH=~/workspace/.cargo/bin:$PATH
cd ~/workspace/bukti-bisnis-nyawit/frontend
cargo build --offline
./target/debug/bukti-bisnis-frontend          # GUI
./target/debug/bukti-bisnis-frontend --smoke  # headless: login+dashboard+employees, exit 0 bila sukses
```

## Batas jujur

- Tambah Karyawan membuat data contoh otomatis (nama/email unik berbasis
  waktu), belum ada form isian manual.
- Check-in hanya untuk karyawan pertama sesuai spesifikasi bukti.
- Panggilan API blocking di thread UI (timeout 4–5 detik); cukup untuk
  localhost, bukan untuk backend jauh/lambat.
- Verifikasi visual GUI belum terbukti di VM ini: di Xvfb jendela gagal
  dibuat (`Failed to create surface for any enabled backend`) karena VM
  tidak punya GPU/Vulkan ICD (tidak ada lavapipe/swiftshader); aplikasi
  kini mencetak error itu ke stderr, tidak diam. Di mesin ber-GPU
  (Wayland/X11) jendela diharapkan terbuka normal. Jalur data dibuktikan
  lewat `--smoke`.
