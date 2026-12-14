# HDIR Attendance — Rust Backend + Full PWA

Aplikasi manajemen kehadiran karyawan dan portal HR multi-platform yang terinspirasi dari [HDIRApp-AttendanceApp](https://github.com/YanNotTamm/HDIRApp-AttendanceApp), dibangun ulang dengan backend **Rust (Axum + Tokio + SQLx SQLite)** dan antarmuka **Progressive Web App (React + TypeScript + Vite + Tailwind CSS + GSAP + Workbox)**.

## Fitur Utama (Lebih Lengkap dari Versi Referensi)

### Backend (`backend/`)
- **Geofencing GPS Server-Side**: Validasi koordinat & perhitungan jarak Haversine terhadap lokasi kantor (`normal` jika di dalam radius, `remote` + `pending` jika di luar radius).
- **Verifikasi Wajah & Liveness 2-Frame (Pure Rust)**: Mendukung JPEG, PNG, dan WebP (maks 4 MB), ekstraksi deskriptor 128-dimensi di server + jarak Euclidean + opsional deteksi keaktifan 2-frame anti-foto statis.
- **Shift Kerja & Hari Libur**: Dukungan banyak shift (`start_time`, `end_time`, `grace_minutes`, `work_days`, timezone `Asia/Jakarta`), kalkulasi keterlambatan & pulang cepat otomatis, serta kalender hari libur nasional/perusahaan.
- **Cuti Penuh, Setengah Hari & Lampiran**: Mendukung `full`, `half_morning` (0.5), `half_afternoon` (0.5), pemotongan kuota transaksional, pengembalian kuota saat ditolak, dan unggah lampiran (surat dokter).
- **Pengajuan Lembur & Koreksi Absen**: Pengajuan lembur serta koreksi absen lupa check-in/out dengan persetujuan HR.
- **Device Binding Penuh**: Pendaftaran & pencabutan perangkat per user, lengkap dengan sakelar kebijakan `enforce_device_binding` di menu Pengaturan Admin.
- **Real-Time SSE & Notifikasi In-App**: Stream `/api/v1/events/stream` untuk pembaruan real-time ke Portal HR dan inbox notifikasi karyawan.
- **Laporan & Ekspor CSV**: Rekap harian (jam kerja, telat, pulang cepat, lembur disetujui) dan ekspor CSV ber-BOM UTF-8.
- **Keamanan**: Password hashing Argon2id, access JWT (1 jam) + rotating SHA-256 refresh token dengan pembersihan otomatis tiap jam, RBAC (`admin`, `hr`, `employee`), rate limiting per IP, dan akses file terautentikasi.

### PWA Frontend (`pwa/`)
- **Installable & Offline-First**: Web App Manifest lengkap (`192x192`, `512x512`, `maskable`), Service Worker Workbox (`vite-plugin-pwa`), dan antrean offline IndexedDB (`attendance_queue`) yang otomatis sinkron saat kembali online.
- **Desain Editorial Mobile-Friendly + GSAP**: Navigasi bawah 5-menu di mobile + sidebar di desktop, micro-interaksi GSAP dengan dukungan `prefers-reduced-motion`.

## Menjalankan Secara Lokal

### 1. Backend (Rust)
```powershell
cd backend
Copy-Item .env.example .env
# Edit .env dan pastikan JWT_SECRET minimal 16 karakter acak
cargo run
```
Backend berjalan di `http://127.0.0.1:8080` (API prefix: `/api/v1`). Saat boot pertama kali, migrasi SQLite dan data demo otomatis dibuat.

### 2. Frontend PWA
```powershell
cd pwa
npm install
npm run dev
```
Akses aplikasi di `http://localhost:5173`. Proxy `/api` otomatis mengarah ke `http://127.0.0.1:8080`.

### Kredensial Demo (Hanya untuk Pengembangan Lokal)
| Role | Email | Password |
|---|---|---|
| Admin | `admin@hdir.local` | `Admin123!` |
| HR | `hr@hdir.local` | `Hr123456!` |
| Employee | `employee@hdir.local` | `Employee123!` |

## Verifikasi & Pengujian
- Unit & Integration Tests Backend: `cd backend; cargo test`
- Build Backend: `cd backend; cargo build`
- Build PWA (TypeScript + Vite + Service Worker): `cd pwa; npm run build`

## Catatan Teknis Jujur
- Verifikasi wajah di Rust menggunakan deskriptor visual deterministik pure-Rust (grid luminansi spasial + gradien Sobel 128-dimensi) agar 100% portabel tanpa dependency binary C++/ONNX eksternal; untuk akurasi biometrik skala produksi besar dapat ditingkatkan ke ONNX FaceNet/ArcFace (`ort`) di `backend/src/services/face.rs`.
- Notifikasi browser aktif saat aplikasi/tab terbuka via SSE; Web Push background saat browser tertutup penuh memerlukan konfigurasi VAPID key eksternal.
