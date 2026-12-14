import React, { useEffect, useRef, useState } from 'react';
import { LogOut, Smartphone, Trash2 } from 'lucide-react';
import { useAuth } from '../context/AuthContext';
import { apiFetch } from '../lib/api';
import { getDeviceMetadata } from '../lib/device';
import { useGsapReveal } from '../lib/motion';
import { FaceCamera } from '../components/FaceCamera';
import { StatusBadge } from '../components/StatusBadge';
import { DeviceItem } from '../types';

export function ProfilePage() {
  const { user, refreshProfile, logout } = useAuth();
  const rootRef = useRef<HTMLDivElement>(null);

  const [devices, setDevices] = useState<DeviceItem[]>([]);
  const [faceMsg, setFaceMsg] = useState<string | null>(null);
  const [pwCurrent, setPwCurrent] = useState('');
  const [pwNew, setPwNew] = useState('');
  const [pwMsg, setPwMsg] = useState<string | null>(null);

  useGsapReveal(rootRef, []);

  const loadDevices = () => {
    apiFetch<DeviceItem[]>('/devices').then(setDevices).catch(() => {});
  };

  useEffect(() => {
    loadDevices();
  }, []);

  const handleEnrollFace = async (photoB64: string) => {
    setFaceMsg('Menyimpan deskriptor wajah...');
    try {
      await apiFetch('/face/enroll', {
        method: 'POST',
        body: JSON.stringify({ photo_base64: photoB64 }),
      });
      await refreshProfile();
      setFaceMsg('Wajah berhasil didaftarkan.');
    } catch (err) {
      setFaceMsg(err instanceof Error ? err.message : 'Gagal mendaftarkan wajah');
    }
  };

  const handleBindCurrentDevice = async () => {
    const meta = getDeviceMetadata();
    await apiFetch('/devices/bind', {
      method: 'POST',
      body: JSON.stringify(meta),
    });
    loadDevices();
  };

  const handleRevokeDevice = async (id: number) => {
    await apiFetch(`/devices/${id}`, { method: 'DELETE' });
    loadDevices();
  };

  const handleChangePassword = async (e: React.FormEvent) => {
    e.preventDefault();
    setPwMsg(null);
    try {
      await apiFetch('/auth/change-password', {
        method: 'POST',
        body: JSON.stringify({ current_password: pwCurrent, new_password: pwNew }),
      });
      setPwCurrent('');
      setPwNew('');
      setPwMsg('Kata sandi berhasil diperbarui.');
    } catch (err) {
      setPwMsg(err instanceof Error ? err.message : 'Gagal mengubah kata sandi');
    }
  };

  return (
    <div ref={rootRef} className="space-y-6">
      <div data-reveal className="flex items-end justify-between">
        <div>
          <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
            Identitas & Keamanan
          </p>
          <h1 className="text-2xl font-bold tracking-tight mt-0.5">Profil Karyawan</h1>
        </div>
        <button
          onClick={logout}
          className="md:hidden inline-flex items-center gap-1.5 rounded-xl border border-[#FECACA] bg-[#FEE2E2] px-3 py-2 text-xs font-semibold text-[#B91C1C]"
        >
          <LogOut className="w-3.5 h-3.5" />
          Keluar
        </button>
      </div>

      {/* Info Card */}
      <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5 grid grid-cols-1 sm:grid-cols-2 gap-4">
        <div>
          <div className="text-[10px] uppercase tracking-widest text-[#6B6963]">Nama / Kode</div>
          <div className="text-sm font-semibold mt-0.5">
            {user?.name} <span className="font-mono-num text-xs text-[#6B6963]">({user?.employee_code})</span>
          </div>
        </div>
        <div>
          <div className="text-[10px] uppercase tracking-widest text-[#6B6963]">Email / Role</div>
          <div className="text-sm font-medium mt-0.5">
            {user?.email} · <span className="uppercase font-mono-num text-xs">{user?.role}</span>
          </div>
        </div>
        <div>
          <div className="text-[10px] uppercase tracking-widest text-[#6B6963]">Departemen & Kantor</div>
          <div className="text-sm mt-0.5">
            {user?.department_name ?? '-'} · {user?.office_name ?? '-'}
          </div>
        </div>
        <div>
          <div className="text-[10px] uppercase tracking-widest text-[#6B6963]">Status Wajah</div>
          <div className="mt-1">
            <StatusBadge value={user?.face_enrolled ? 'approved' : 'pending'} />
          </div>
        </div>
      </div>

      {/* Face Enrollment */}
      <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-3">
        <h2 className="text-sm font-bold">Registrasi Biometrik Wajah</h2>
        <p className="text-xs text-[#6B6963]">
          Ambil foto wajah dengan pencahayaan merata. Foto digunakan untuk mencocokkan selfie check-in.
        </p>
        <FaceCamera
          captureLiveness={false}
          label={user?.face_enrolled ? 'Perbarui Foto Wajah' : 'Daftarkan Wajah'}
          onCapture={(b64) => handleEnrollFace(b64)}
        />
        {faceMsg && <p className="text-xs font-medium text-[#111110]">{faceMsg}</p>}
      </div>

      {/* Device Binding */}
      <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-3">
        <div className="flex items-center justify-between gap-2">
          <div>
            <h2 className="text-sm font-bold">Perangkat Terdaftar (Device Binding)</h2>
            <p className="text-xs text-[#6B6963]">Daftarkan browser/HP ini untuk absensi tepercaya.</p>
          </div>
          <button
            onClick={handleBindCurrentDevice}
            className="inline-flex items-center gap-1.5 rounded-xl bg-[#111110] px-3.5 py-2 text-xs font-semibold text-white shrink-0"
          >
            <Smartphone className="w-3.5 h-3.5" />
            Daftarkan Perangkat Ini
          </button>
        </div>

        <div className="space-y-2">
          {devices.map((d) => (
            <div
              key={d.id}
              className="flex items-center justify-between rounded-xl border border-[#E4E2DC] px-3.5 py-2.5"
            >
              <div>
                <div className="text-xs font-semibold">{d.device_name ?? d.device_uid}</div>
                <div className="font-mono-num text-[11px] text-[#6B6963]">{d.device_uid}</div>
              </div>
              <button
                onClick={() => handleRevokeDevice(d.id)}
                className="p-2 text-[#6B6963] hover:text-[#B91C1C]"
                aria-label="Hapus perangkat"
              >
                <Trash2 className="w-4 h-4" />
              </button>
            </div>
          ))}
        </div>
      </div>

      {/* Change Password */}
      <form
        data-reveal
        onSubmit={handleChangePassword}
        className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-3"
      >
        <h2 className="text-sm font-bold">Ubah Kata Sandi</h2>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <input
            type="password"
            required
            placeholder="Kata sandi saat ini"
            value={pwCurrent}
            onChange={(e) => setPwCurrent(e.target.value)}
            className="rounded-xl border border-[#E4E2DC] px-3.5 py-2.5 text-sm"
          />
          <input
            type="password"
            required
            minLength={8}
            placeholder="Kata sandi baru (min 8 karakter)"
            value={pwNew}
            onChange={(e) => setPwNew(e.target.value)}
            className="rounded-xl border border-[#E4E2DC] px-3.5 py-2.5 text-sm"
          />
        </div>
        {pwMsg && <p className="text-xs font-medium">{pwMsg}</p>}
        <button
          type="submit"
          className="rounded-xl border border-[#111110] px-4 py-2.5 text-xs font-semibold text-[#111110] hover:bg-[#111110] hover:text-white transition-colors"
        >
          Simpan Kata Sandi Baru
        </button>
      </form>
    </div>
  );
}
