import { useEffect, useRef, useState } from 'react';
import { Link } from 'react-router-dom';
import { ArrowUpRight } from 'lucide-react';
import { apiFetch } from '../../lib/api';
import { useRealtime } from '../../context/RealtimeContext';
import { useGsapReveal } from '../../lib/motion';
import { AttendanceRecord, TodaySummary } from '../../types';
import { StatusBadge } from '../../components/StatusBadge';

export function AdminDashboardPage() {
  const rootRef = useRef<HTMLDivElement>(null);
  const { lastEventTick } = useRealtime();
  const [summary, setSummary] = useState<TodaySummary | null>(null);
  const [recent, setRecent] = useState<AttendanceRecord[]>([]);

  useGsapReveal(rootRef, [summary?.date]);

  useEffect(() => {
    apiFetch<TodaySummary>('/attendance/today-summary').then(setSummary).catch(() => {});
    apiFetch<AttendanceRecord[]>('/attendance/history').then((r) => setRecent(r.slice(0, 10))).catch(() => {});
  }, [lastEventTick]);

  return (
    <div ref={rootRef} className="space-y-6">
      <div data-reveal className="flex items-end justify-between gap-3">
        <div>
          <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
            HR Command Center · Live SSE
          </p>
          <h1 className="text-2xl font-bold tracking-tight mt-0.5">Ringkasan Hari Ini</h1>
        </div>
        <Link
          to="/admin/approvals"
          className="inline-flex items-center gap-1.5 rounded-xl bg-[#111110] px-4 py-2.5 text-xs font-semibold text-white"
        >
          Pusat Persetujuan ({summary?.pending_approvals.total ?? 0})
          <ArrowUpRight className="w-3.5 h-3.5" />
        </Link>
      </div>

      {/* KPI Grid */}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
        {[
          { label: 'Karyawan Aktif', val: summary?.total_active_employees ?? '-' },
          { label: 'Hadir Hari Ini', val: summary?.present_today ?? '-' },
          { label: 'Terlambat', val: summary?.late_today ?? '-' },
          { label: 'Absen Jarak Jauh', val: summary?.remote_today ?? '-' },
        ].map((k) => (
          <div key={k.label} data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5">
            <div className="text-[10px] font-semibold uppercase tracking-widest text-[#6B6963]">
              {k.label}
            </div>
            <div className="font-mono-num text-3xl font-bold mt-2">{k.val}</div>
          </div>
        ))}
      </div>

      {/* Pending Breakdown */}
      {summary && (
        <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5">
          <div className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-3">
            Antrean Persetujuan
          </div>
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 text-sm">
            <div className="rounded-xl bg-[#F5F4F0] p-3">
              <div className="text-xs text-[#6B6963]">Absen Remote</div>
              <div className="font-mono-num text-lg font-bold mt-0.5">
                {summary.pending_approvals.remote_attendance}
              </div>
            </div>
            <div className="rounded-xl bg-[#F5F4F0] p-3">
              <div className="text-xs text-[#6B6963]">Pengajuan Cuti</div>
              <div className="font-mono-num text-lg font-bold mt-0.5">
                {summary.pending_approvals.leaves}
              </div>
            </div>
            <div className="rounded-xl bg-[#F5F4F0] p-3">
              <div className="text-xs text-[#6B6963]">Lembur</div>
              <div className="font-mono-num text-lg font-bold mt-0.5">
                {summary.pending_approvals.overtime}
              </div>
            </div>
            <div className="rounded-xl bg-[#F5F4F0] p-3">
              <div className="text-xs text-[#6B6963]">Koreksi Absen</div>
              <div className="font-mono-num text-lg font-bold mt-0.5">
                {summary.pending_approvals.corrections}
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Recent Feed */}
      <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-3">
        <h2 className="text-sm font-bold">Aktivitas Absensi Terbaru</h2>
        <div className="divide-y divide-[#E4E2DC]">
          {recent.map((r) => (
            <div key={r.id} className="py-3 flex items-center justify-between gap-3">
              <div>
                <div className="text-sm font-semibold">
                  {r.user_name}{' '}
                  <span className="font-mono-num text-xs text-[#6B6963]">({r.employee_code})</span>
                </div>
                <div className="font-mono-num text-xs text-[#6B6963]">
                  {r.local_date} · Check-{r.check_type.toUpperCase()} ·{' '}
                  {new Date(r.timestamp).toLocaleTimeString('id-ID', {
                    hour: '2-digit',
                    minute: '2-digit',
                  })}
                </div>
              </div>
              <div className="flex items-center gap-1.5">
                <StatusBadge value={r.mode} />
                <StatusBadge value={r.status} />
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
