import { useEffect, useRef, useState } from 'react';
import { Link } from 'react-router-dom';
import { ArrowUpRight, Calendar, Clock, MapPin, ShieldAlert } from 'lucide-react';
import { useAuth } from '../context/AuthContext';
import { apiFetch } from '../lib/api';
import { useGsapReveal } from '../lib/motion';
import { LeaveQuota, TodayAttendance } from '../types';
import { StatusBadge } from '../components/StatusBadge';

export function HomePage() {
  const { user } = useAuth();
  const rootRef = useRef<HTMLDivElement>(null);
  const [now, setNow] = useState(() => new Date());
  const [today, setToday] = useState<TodayAttendance | null>(null);
  const [quotas, setQuotas] = useState<LeaveQuota[]>([]);

  useGsapReveal(rootRef, [today?.local_date]);

  useEffect(() => {
    const id = setInterval(() => setNow(new Date()), 1000);
    return () => clearInterval(id);
  }, []);

  useEffect(() => {
    apiFetch<TodayAttendance>('/attendance/today').then(setToday).catch(() => {});
    apiFetch<LeaveQuota[]>('/leave/quotas').then(setQuotas).catch(() => {});
  }, []);

  const annualQuota = quotas.find((q) => q.leave_type_name.includes('Tahunan')) ?? quotas[0];

  return (
    <div ref={rootRef} className="space-y-6">
      {/* Editorial Hero Clock */}
      <section
        data-reveal
        className="rounded-2xl border border-[#E4E2DC] bg-white p-5 sm:p-7 flex flex-col sm:flex-row sm:items-end sm:justify-between gap-5"
      >
        <div>
          <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
            {now.toLocaleDateString('id-ID', {
              weekday: 'long',
              day: 'numeric',
              month: 'long',
              year: 'numeric',
            })}
          </p>
          <div className="font-mono-num text-4xl sm:text-5xl font-semibold tracking-tight mt-1">
            {now.toLocaleTimeString('id-ID', { hour12: false })}
          </div>
          <p className="mt-2 text-sm text-[#6B6963]">
            Halo, <span className="font-semibold text-[#111110]">{user?.name}</span> ·{' '}
            {user?.shift_name ?? 'Shift Reguler'} ({user?.shift_start_time ?? '08:00'}–
            {user?.shift_end_time ?? '17:00'})
          </p>
        </div>

        <Link
          to="/attendance"
          className="inline-flex items-center justify-center gap-2 rounded-xl bg-[#111110] px-5 py-3.5 text-sm font-semibold text-[#F5F4F0] active:scale-95 transition-transform"
        >
          <Clock className="w-4 h-4" />
          {!today?.checked_in
            ? 'Check-In Sekarang'
            : !today?.checked_out
            ? 'Check-Out Sekarang'
            : 'Lihat Status Absen'}
          <ArrowUpRight className="w-4 h-4" />
        </Link>
      </section>

      {!user?.face_enrolled && (
        <div
          data-reveal
          className="rounded-2xl border border-[#FDE68A] bg-[#FEF3C7] p-4 flex items-center justify-between gap-3"
        >
          <div className="flex items-center gap-3">
            <ShieldAlert className="w-5 h-5 text-[#B45309] shrink-0" />
            <div>
              <div className="text-sm font-semibold text-[#92400E]">Wajah belum terdaftar</div>
              <p className="text-xs text-[#92400E]/90">
                Daftarkan foto wajah di Profil sebelum melakukan check-in harian.
              </p>
            </div>
          </div>
          <Link
            to="/profile"
            className="shrink-0 rounded-lg bg-[#92400E] px-3 py-2 text-xs font-semibold text-white"
          >
            Daftar
          </Link>
        </div>
      )}

      {/* Bento Summary */}
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
        <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5">
          <div className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
            Check-In Hari Ini
          </div>
          <div className="mt-2 flex items-baseline justify-between">
            <span className="font-mono-num text-2xl font-semibold">
              {today?.check_in
                ? new Date(today.check_in.timestamp).toLocaleTimeString('id-ID', {
                    hour: '2-digit',
                    minute: '2-digit',
                  })
                : '--:--'}
            </span>
            {today?.check_in && <StatusBadge value={today.check_in.status} />}
          </div>
          <p className="mt-2 text-xs text-[#6B6963]">
            {today?.check_in
              ? `${today.check_in.mode === 'normal' ? 'Dalam radius kantor' : 'Mode jarak jauh'}${
                  today.check_in.late_minutes > 0 ? ` · Telat ${today.check_in.late_minutes}m` : ''
                }`
              : 'Belum melakukan absen masuk'}
          </p>
        </div>

        <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5">
          <div className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
            Check-Out Hari Ini
          </div>
          <div className="mt-2 flex items-baseline justify-between">
            <span className="font-mono-num text-2xl font-semibold">
              {today?.check_out
                ? new Date(today.check_out.timestamp).toLocaleTimeString('id-ID', {
                    hour: '2-digit',
                    minute: '2-digit',
                  })
                : '--:--'}
            </span>
            {today?.check_out && <StatusBadge value={today.check_out.status} />}
          </div>
          <p className="mt-2 text-xs text-[#6B6963]">
            {today?.check_out ? 'Absen pulang tercatat' : 'Menunggu waktu pulang'}
          </p>
        </div>

        <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5">
          <div className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
            Sisa Kuota Cuti
          </div>
          <div className="mt-2 flex items-baseline gap-1.5">
            <span className="font-mono-num text-2xl font-semibold">
              {annualQuota ? annualQuota.remaining_days : '-'}
            </span>
            <span className="text-xs text-[#6B6963]">
              / {annualQuota ? annualQuota.quota_days : '-'} hari
            </span>
          </div>
          <p className="mt-2 text-xs text-[#6B6963] truncate">
            {annualQuota?.leave_type_name ?? 'Cuti Tahunan'}
          </p>
        </div>
      </div>

      {/* Office & Quick Actions */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5 flex items-start gap-3.5">
          <div className="rounded-xl bg-[#F5F4F0] p-2.5 text-[#111110]">
            <MapPin className="w-5 h-5" />
          </div>
          <div>
            <div className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
              Lokasi Kantor Terdaftar
            </div>
            <div className="font-semibold text-sm mt-1">{user?.office_name ?? 'Belum ditetapkan'}</div>
            <div className="font-mono-num text-xs text-[#6B6963] mt-0.5">
              Radius geofence {user?.office_radius_meters ?? 100} meter
            </div>
          </div>
        </div>

        <Link
          data-reveal
          to="/requests"
          className="rounded-2xl border border-[#E4E2DC] bg-white p-5 flex items-center justify-between hover:border-[#111110] transition-colors"
        >
          <div className="flex items-start gap-3.5">
            <div className="rounded-xl bg-[#F5F4F0] p-2.5 text-[#111110]">
              <Calendar className="w-5 h-5" />
            </div>
            <div>
              <div className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
                Pengajuan Karyawan
              </div>
              <div className="font-semibold text-sm mt-1">Cuti (Penuh / Setengah Hari), Lembur & Koreksi</div>
            </div>
          </div>
          <ArrowUpRight className="w-4 h-4 text-[#6B6963]" />
        </Link>
      </div>
    </div>
  );
}
