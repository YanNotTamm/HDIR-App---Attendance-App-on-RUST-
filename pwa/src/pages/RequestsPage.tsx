import React, { useEffect, useRef, useState } from 'react';
import { apiFetch } from '../lib/api';
import { useGsapReveal } from '../lib/motion';
import { CorrectionRequest, LeaveQuota, LeaveRequest, LeaveType, OvertimeRequest } from '../types';
import { StatusBadge } from '../components/StatusBadge';

export function RequestsPage() {
  const rootRef = useRef<HTMLDivElement>(null);
  const [tab, setTab] = useState<'leave' | 'overtime' | 'correction'>('leave');

  const [leaveTypes, setLeaveTypes] = useState<LeaveType[]>([]);
  const [quotas, setQuotas] = useState<LeaveQuota[]>([]);
  const [leaves, setLeaves] = useState<LeaveRequest[]>([]);
  const [overtimes, setOvertimes] = useState<OvertimeRequest[]>([]);
  const [corrections, setCorrections] = useState<CorrectionRequest[]>([]);
  const [feedback, setFeedback] = useState<string | null>(null);

  // Leave form
  const [leaveTypeId, setLeaveTypeId] = useState<number>(1);
  const [dayType, setDayType] = useState<'full' | 'half_morning' | 'half_afternoon'>('full');
  const [startDate, setStartDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [endDate, setEndDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [leaveReason, setLeaveReason] = useState('');
  const [attachmentB64, setAttachmentB64] = useState<string | undefined>(undefined);

  // Overtime form
  const [workDate, setWorkDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [otStart, setOtStart] = useState('17:30');
  const [otEnd, setOtEnd] = useState('19:30');
  const [otReason, setOtReason] = useState('');

  // Correction form
  const [corrDate, setCorrDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [corrType, setCorrType] = useState<'in' | 'out'>('in');
  const [corrTime, setCorrTime] = useState('08:00');
  const [corrReason, setCorrReason] = useState('');

  useGsapReveal(rootRef, [tab]);

  const loadAll = () => {
    apiFetch<LeaveType[]>('/leave/types').then((t) => {
      setLeaveTypes(t);
      if (t[0]) setLeaveTypeId(t[0].id);
    }).catch(() => {});
    apiFetch<LeaveQuota[]>('/leave/quotas').then(setQuotas).catch(() => {});
    apiFetch<LeaveRequest[]>('/leave/requests').then(setLeaves).catch(() => {});
    apiFetch<OvertimeRequest[]>('/overtime').then(setOvertimes).catch(() => {});
    apiFetch<CorrectionRequest[]>('/corrections').then(setCorrections).catch(() => {});
  };

  useEffect(() => {
    loadAll();
  }, []);

  const submitLeave = async (e: React.FormEvent) => {
    e.preventDefault();
    setFeedback(null);
    try {
      await apiFetch('/leave/requests', {
        method: 'POST',
        body: JSON.stringify({
          leave_type_id: leaveTypeId,
          start_date: startDate,
          end_date: dayType === 'full' ? endDate : startDate,
          day_type: dayType,
          reason: leaveReason,
          attachment_base64: attachmentB64,
        }),
      });
      setLeaveReason('');
      setAttachmentB64(undefined);
      setFeedback('Pengajuan cuti berhasil dikirim.');
      loadAll();
    } catch (err) {
      setFeedback(err instanceof Error ? err.message : 'Gagal mengajukan cuti');
    }
  };

  const submitOvertime = async (e: React.FormEvent) => {
    e.preventDefault();
    setFeedback(null);
    try {
      await apiFetch('/overtime', {
        method: 'POST',
        body: JSON.stringify({
          work_date: workDate,
          start_time: otStart,
          end_time: otEnd,
          reason: otReason,
        }),
      });
      setOtReason('');
      setFeedback('Pengajuan lembur berhasil dikirim.');
      loadAll();
    } catch (err) {
      setFeedback(err instanceof Error ? err.message : 'Gagal mengajukan lembur');
    }
  };

  const submitCorrection = async (e: React.FormEvent) => {
    e.preventDefault();
    setFeedback(null);
    try {
      await apiFetch('/corrections', {
        method: 'POST',
        body: JSON.stringify({
          target_date: corrDate,
          check_type: corrType,
          requested_timestamp: `${corrDate}T${corrTime}:00+07:00`,
          reason: corrReason,
        }),
      });
      setCorrReason('');
      setFeedback('Pengajuan koreksi absen berhasil dikirim.');
      loadAll();
    } catch (err) {
      setFeedback(err instanceof Error ? err.message : 'Gagal mengajukan koreksi');
    }
  };

  const handleAttachment = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string') setAttachmentB64(reader.result);
    };
    reader.readAsDataURL(file);
  };

  return (
    <div ref={rootRef} className="space-y-5">
      <div data-reveal>
        <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
          Layanan Mandiri Karyawan
        </p>
        <h1 className="text-2xl font-bold tracking-tight mt-0.5">Pengajuan Cuti, Lembur & Koreksi</h1>
      </div>

      {/* Tabs */}
      <div data-reveal className="inline-flex rounded-xl border border-[#E4E2DC] bg-white p-1 gap-1">
        {[
          { id: 'leave', label: 'Cuti' },
          { id: 'overtime', label: 'Lembur' },
          { id: 'correction', label: 'Koreksi Absen' },
        ].map((t) => (
          <button
            key={t.id}
            onClick={() => setTab(t.id as typeof tab)}
            className={`rounded-lg px-4 py-2 text-xs font-semibold transition-colors ${
              tab === t.id ? 'bg-[#111110] text-[#F5F4F0]' : 'text-[#6B6963] hover:text-[#111110]'
            }`}
          >
            {t.label}
          </button>
        ))}
      </div>

      {feedback && (
        <div className="rounded-xl border border-[#E4E2DC] bg-white px-4 py-2.5 text-xs font-medium">
          {feedback}
        </div>
      )}

      {tab === 'leave' && (
        <div className="space-y-5">
          <div data-reveal className="grid grid-cols-1 sm:grid-cols-3 gap-3">
            {quotas.map((q) => (
              <div key={q.id} className="rounded-2xl border border-[#E4E2DC] bg-white p-4">
                <div className="text-[10px] font-semibold uppercase tracking-widest text-[#6B6963]">
                  {q.leave_type_name}
                </div>
                <div className="font-mono-num text-xl font-bold mt-1">
                  {q.remaining_days} <span className="text-xs font-normal text-[#6B6963]">/ {q.quota_days} hari</span>
                </div>
              </div>
            ))}
          </div>

          <form
            data-reveal
            onSubmit={submitLeave}
            className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-4"
          >
            <h2 className="text-sm font-bold">Form Pengajuan Cuti</h2>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div>
                <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1">
                  Jenis Cuti
                </label>
                <select
                  value={leaveTypeId}
                  onChange={(e) => setLeaveTypeId(Number(e.target.value))}
                  className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm bg-white"
                >
                  {leaveTypes.map((lt) => (
                    <option key={lt.id} value={lt.id}>
                      {lt.name} {lt.requires_attachment ? '(Wajib Lampiran)' : ''}
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1">
                  Durasi Hari
                </label>
                <select
                  value={dayType}
                  onChange={(e) => setDayType(e.target.value as typeof dayType)}
                  className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm bg-white"
                >
                  <option value="full">Hari Penuh (1 hari/hari kerja)</option>
                  <option value="half_morning">Setengah Hari — Pagi (0.5)</option>
                  <option value="half_afternoon">Setengah Hari — Siang (0.5)</option>
                </select>
              </div>
              <div>
                <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1">
                  Tanggal Mulai
                </label>
                <input
                  type="date"
                  value={startDate}
                  onChange={(e) => setStartDate(e.target.value)}
                  className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm"
                />
              </div>
              {dayType === 'full' && (
                <div>
                  <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1">
                    Tanggal Selesai
                  </label>
                  <input
                    type="date"
                    value={endDate}
                    onChange={(e) => setEndDate(e.target.value)}
                    className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm"
                  />
                </div>
              )}
            </div>
            <div>
              <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1">
                Alasan
              </label>
              <textarea
                rows={2}
                required
                value={leaveReason}
                onChange={(e) => setLeaveReason(e.target.value)}
                className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm"
              />
            </div>
            <div>
              <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1">
                Lampiran Gambar / Surat Dokter (Opsional/Sesuai Jenis)
              </label>
              <input
                type="file"
                accept="image/jpeg,image/png,image/webp"
                onChange={handleAttachment}
                className="text-xs text-[#6B6963]"
              />
            </div>
            <button
              type="submit"
              className="rounded-xl bg-[#111110] px-5 py-3 text-xs font-semibold text-[#F5F4F0]"
            >
              Ajukan Cuti
            </button>
          </form>

          <div data-reveal className="space-y-2.5">
            {leaves.map((l) => (
              <div
                key={l.id}
                className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex items-center justify-between gap-3"
              >
                <div>
                  <div className="flex items-center gap-2">
                    <span className="text-sm font-semibold">{l.leave_type_name}</span>
                    <span className="font-mono-num text-xs text-[#6B6963]">{l.total_days} hari</span>
                  </div>
                  <div className="font-mono-num text-xs text-[#6B6963] mt-0.5">
                    {l.start_date} → {l.end_date} ({l.day_type})
                  </div>
                  <p className="text-xs text-[#6B6963] mt-1">{l.reason}</p>
                </div>
                <StatusBadge value={l.status} />
              </div>
            ))}
          </div>
        </div>
      )}

      {tab === 'overtime' && (
        <div className="space-y-5">
          <form
            data-reveal
            onSubmit={submitOvertime}
            className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-4"
          >
            <h2 className="text-sm font-bold">Form Pengajuan Lembur</h2>
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
              <div>
                <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1">
                  Tanggal
                </label>
                <input
                  type="date"
                  value={workDate}
                  onChange={(e) => setWorkDate(e.target.value)}
                  className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm"
                />
              </div>
              <div>
                <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1">
                  Mulai
                </label>
                <input
                  type="time"
                  value={otStart}
                  onChange={(e) => setOtStart(e.target.value)}
                  className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm"
                />
              </div>
              <div>
                <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1">
                  Selesai
                </label>
                <input
                  type="time"
                  value={otEnd}
                  onChange={(e) => setOtEnd(e.target.value)}
                  className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm"
                />
              </div>
            </div>
            <textarea
              rows={2}
              required
              placeholder="Tugas yang dikerjakan saat lembur..."
              value={otReason}
              onChange={(e) => setOtReason(e.target.value)}
              className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm"
            />
            <button
              type="submit"
              className="rounded-xl bg-[#111110] px-5 py-3 text-xs font-semibold text-[#F5F4F0]"
            >
              Ajukan Lembur
            </button>
          </form>

          <div data-reveal className="space-y-2.5">
            {overtimes.map((o) => (
              <div
                key={o.id}
                className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex items-center justify-between gap-3"
              >
                <div>
                  <div className="font-mono-num text-xs font-semibold">
                    {o.work_date} · {o.start_time}–{o.end_time} ({o.duration_minutes} menit)
                  </div>
                  <p className="text-xs text-[#6B6963] mt-1">{o.reason}</p>
                </div>
                <StatusBadge value={o.status} />
              </div>
            ))}
          </div>
        </div>
      )}

      {tab === 'correction' && (
        <div className="space-y-5">
          <form
            data-reveal
            onSubmit={submitCorrection}
            className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-4"
          >
            <h2 className="text-sm font-bold">Form Koreksi Absensi (Lupa Check-In/Out)</h2>
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
              <input
                type="date"
                value={corrDate}
                onChange={(e) => setCorrDate(e.target.value)}
                className="rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm"
              />
              <select
                value={corrType}
                onChange={(e) => setCorrType(e.target.value as 'in' | 'out')}
                className="rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm bg-white"
              >
                <option value="in">Check-In</option>
                <option value="out">Check-Out</option>
              </select>
              <input
                type="time"
                value={corrTime}
                onChange={(e) => setCorrTime(e.target.value)}
                className="rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm"
              />
            </div>
            <textarea
              rows={2}
              required
              placeholder="Alasan koreksi..."
              value={corrReason}
              onChange={(e) => setCorrReason(e.target.value)}
              className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm"
            />
            <button
              type="submit"
              className="rounded-xl bg-[#111110] px-5 py-3 text-xs font-semibold text-[#F5F4F0]"
            >
              Ajukan Koreksi
            </button>
          </form>

          <div data-reveal className="space-y-2.5">
            {corrections.map((c) => (
              <div
                key={c.id}
                className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex items-center justify-between gap-3"
              >
                <div>
                  <div className="font-mono-num text-xs font-semibold">
                    {c.target_date} · Check-{c.check_type.toUpperCase()}
                  </div>
                  <p className="text-xs text-[#6B6963] mt-1">{c.reason}</p>
                </div>
                <StatusBadge value={c.status} />
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
