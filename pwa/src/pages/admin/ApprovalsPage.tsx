import { useEffect, useRef, useState } from 'react';
import { Check, X } from 'lucide-react';
import { apiFetch } from '../../lib/api';
import { useRealtime } from '../../context/RealtimeContext';
import { useGsapReveal } from '../../lib/motion';
import { AttendanceRecord, CorrectionRequest, LeaveRequest, OvertimeRequest } from '../../types';
import { StatusBadge } from '../../components/StatusBadge';

export function ApprovalsPage() {
  const rootRef = useRef<HTMLDivElement>(null);
  const { lastEventTick } = useRealtime();
  const [tab, setTab] = useState<'remote' | 'leave' | 'overtime' | 'correction'>('remote');

  const [remotes, setRemotes] = useState<AttendanceRecord[]>([]);
  const [leaves, setLeaves] = useState<LeaveRequest[]>([]);
  const [overtimes, setOvertimes] = useState<OvertimeRequest[]>([]);
  const [corrections, setCorrections] = useState<CorrectionRequest[]>([]);

  useGsapReveal(rootRef, [tab]);

  const loadAll = () => {
    apiFetch<AttendanceRecord[]>('/attendance/pending').then(setRemotes).catch(() => {});
    apiFetch<LeaveRequest[]>('/leave/requests').then(setLeaves).catch(() => {});
    apiFetch<OvertimeRequest[]>('/overtime').then(setOvertimes).catch(() => {});
    apiFetch<CorrectionRequest[]>('/corrections').then(setCorrections).catch(() => {});
  };

  useEffect(() => {
    loadAll();
  }, [lastEventTick]);

  const act = async (url: string) => {
    await apiFetch(url, { method: 'POST', body: JSON.stringify({}) });
    loadAll();
  };

  return (
    <div ref={rootRef} className="space-y-5">
      <div data-reveal>
        <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
          Alur Persetujuan HR
        </p>
        <h1 className="text-2xl font-bold tracking-tight mt-0.5">Pusat Persetujuan</h1>
      </div>

      <div data-reveal className="flex flex-wrap gap-1.5 rounded-xl border border-[#E4E2DC] bg-white p-1 w-fit">
        {[
          { id: 'remote', label: `Remote (${remotes.length})` },
          { id: 'leave', label: `Cuti (${leaves.filter((l) => l.status === 'pending').length})` },
          { id: 'overtime', label: `Lembur (${overtimes.filter((o) => o.status === 'pending').length})` },
          { id: 'correction', label: `Koreksi (${corrections.filter((c) => c.status === 'pending').length})` },
        ].map((t) => (
          <button
            key={t.id}
            onClick={() => setTab(t.id as typeof tab)}
            className={`rounded-lg px-3.5 py-2 text-xs font-semibold transition-colors ${
              tab === t.id ? 'bg-[#111110] text-white' : 'text-[#6B6963] hover:text-[#111110]'
            }`}
          >
            {t.label}
          </button>
        ))}
      </div>

      <div className="space-y-3">
        {tab === 'remote' &&
          remotes.map((r) => (
            <div key={r.id} data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
              <div>
                <div className="font-semibold text-sm">{r.user_name} ({r.employee_code})</div>
                <div className="font-mono-num text-xs text-[#6B6963]">
                  {r.local_date} · Check-{r.check_type.toUpperCase()} · Jarak {Math.round(r.distance_meters ?? 0)} m
                </div>
                <p className="text-xs mt-1">Alasan: {r.reason}</p>
              </div>
              <div className="flex gap-2 shrink-0">
                <button
                  onClick={() => act(`/attendance/${r.id}/approve`)}
                  className="inline-flex items-center gap-1 rounded-xl bg-[#166534] px-3.5 py-2 text-xs font-semibold text-white"
                >
                  <Check className="w-3.5 h-3.5" /> Setujui
                </button>
                <button
                  onClick={() => act(`/attendance/${r.id}/reject`)}
                  className="inline-flex items-center gap-1 rounded-xl bg-[#B91C1C] px-3.5 py-2 text-xs font-semibold text-white"
                >
                  <X className="w-3.5 h-3.5" /> Tolak
                </button>
              </div>
            </div>
          ))}

        {tab === 'leave' &&
          leaves.map((l) => (
            <div key={l.id} data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
              <div>
                <div className="flex items-center gap-2">
                  <span className="font-semibold text-sm">{l.user_name}</span>
                  <StatusBadge value={l.status} />
                </div>
                <div className="font-mono-num text-xs text-[#6B6963]">
                  {l.leave_type_name} · {l.start_date} s/d {l.end_date} ({l.total_days} hari, {l.day_type})
                </div>
                <p className="text-xs mt-1">{l.reason}</p>
              </div>
              {l.status !== 'rejected' && (
                <div className="flex gap-2 shrink-0">
                  {l.status === 'pending' && (
                    <button
                      onClick={() => act(`/leave/requests/${l.id}/approve`)}
                      className="inline-flex items-center gap-1 rounded-xl bg-[#166534] px-3.5 py-2 text-xs font-semibold text-white"
                    >
                      <Check className="w-3.5 h-3.5" /> Setujui
                    </button>
                  )}
                  <button
                    onClick={() => act(`/leave/requests/${l.id}/reject`)}
                    className="inline-flex items-center gap-1 rounded-xl bg-[#B91C1C] px-3.5 py-2 text-xs font-semibold text-white"
                  >
                    <X className="w-3.5 h-3.5" /> Tolak
                  </button>
                </div>
              )}
            </div>
          ))}

        {tab === 'overtime' &&
          overtimes.map((o) => (
            <div key={o.id} data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
              <div>
                <div className="flex items-center gap-2">
                  <span className="font-semibold text-sm">{o.user_name}</span>
                  <StatusBadge value={o.status} />
                </div>
                <div className="font-mono-num text-xs text-[#6B6963]">
                  {o.work_date} · {o.start_time}–{o.end_time} ({o.duration_minutes} menit)
                </div>
                <p className="text-xs mt-1">{o.reason}</p>
              </div>
              {o.status === 'pending' && (
                <div className="flex gap-2 shrink-0">
                  <button
                    onClick={() => act(`/overtime/${o.id}/approve`)}
                    className="inline-flex items-center gap-1 rounded-xl bg-[#166534] px-3.5 py-2 text-xs font-semibold text-white"
                  >
                    <Check className="w-3.5 h-3.5" /> Setujui
                  </button>
                  <button
                    onClick={() => act(`/overtime/${o.id}/reject`)}
                    className="inline-flex items-center gap-1 rounded-xl bg-[#B91C1C] px-3.5 py-2 text-xs font-semibold text-white"
                  >
                    <X className="w-3.5 h-3.5" /> Tolak
                  </button>
                </div>
              )}
            </div>
          ))}

        {tab === 'correction' &&
          corrections.map((c) => (
            <div key={c.id} data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
              <div>
                <div className="flex items-center gap-2">
                  <span className="font-semibold text-sm">{c.user_name}</span>
                  <StatusBadge value={c.status} />
                </div>
                <div className="font-mono-num text-xs text-[#6B6963]">
                  {c.target_date} · Check-{c.check_type.toUpperCase()} · {c.requested_timestamp}
                </div>
                <p className="text-xs mt-1">{c.reason}</p>
              </div>
              {c.status === 'pending' && (
                <div className="flex gap-2 shrink-0">
                  <button
                    onClick={() => act(`/corrections/${c.id}/approve`)}
                    className="inline-flex items-center gap-1 rounded-xl bg-[#166534] px-3.5 py-2 text-xs font-semibold text-white"
                  >
                    <Check className="w-3.5 h-3.5" /> Setujui
                  </button>
                  <button
                    onClick={() => act(`/corrections/${c.id}/reject`)}
                    className="inline-flex items-center gap-1 rounded-xl bg-[#B91C1C] px-3.5 py-2 text-xs font-semibold text-white"
                  >
                    <X className="w-3.5 h-3.5" /> Tolak
                  </button>
                </div>
              )}
            </div>
          ))}
      </div>
    </div>
  );
}
