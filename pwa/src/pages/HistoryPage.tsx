import { useEffect, useRef, useState } from 'react';
import { Eye, FileEdit } from 'lucide-react';
import { apiFetch, fetchProtectedBlobUrl } from '../lib/api';
import { useGsapReveal } from '../lib/motion';
import { AttendanceRecord } from '../types';
import { StatusBadge } from '../components/StatusBadge';

export function HistoryPage() {
  const rootRef = useRef<HTMLDivElement>(null);
  const [records, setRecords] = useState<AttendanceRecord[]>([]);
  const [photoPreview, setPhotoPreview] = useState<string | null>(null);
  const [corrTarget, setCorrTarget] = useState<AttendanceRecord | null>(null);
  const [corrTime, setCorrTime] = useState('');
  const [corrReason, setCorrReason] = useState('');
  const [msg, setMsg] = useState<string | null>(null);

  useGsapReveal(rootRef, [records.length]);

  const loadHistory = () => {
    apiFetch<AttendanceRecord[]>('/attendance/history').then(setRecords).catch(() => {});
  };

  useEffect(() => {
    loadHistory();
  }, []);

  const viewPhoto = async (relUrl: string) => {
    try {
      const url = await fetchProtectedBlobUrl(relUrl);
      setPhotoPreview(url);
    } catch {
      setMsg('Gagal memuat foto selfie');
    }
  };

  const submitCorrection = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!corrTarget || !corrTime || !corrReason.trim()) return;
    try {
      const isoTs = `${corrTarget.local_date}T${corrTime}:00+07:00`;
      await apiFetch('/corrections', {
        method: 'POST',
        body: JSON.stringify({
          attendance_id: corrTarget.id,
          target_date: corrTarget.local_date,
          check_type: corrTarget.check_type,
          requested_timestamp: isoTs,
          reason: corrReason.trim(),
        }),
      });
      setCorrTarget(null);
      setCorrReason('');
      setMsg('Pengajuan koreksi dikirim ke HR.');
    } catch (err) {
      setMsg(err instanceof Error ? err.message : 'Gagal mengajukan koreksi');
    }
  };

  return (
    <div ref={rootRef} className="space-y-5">
      <div data-reveal>
        <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
          Catatan Kehadiran
        </p>
        <h1 className="text-2xl font-bold tracking-tight mt-0.5">Riwayat Absensi</h1>
      </div>

      {msg && (
        <div className="rounded-xl border border-[#E4E2DC] bg-white px-4 py-2.5 text-xs font-medium">
          {msg}
        </div>
      )}

      <div className="space-y-3">
        {records.length === 0 ? (
          <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-8 text-center text-sm text-[#6B6963]">
            Belum ada riwayat absensi.
          </div>
        ) : (
          records.map((r) => (
            <div
              key={r.id}
              data-reveal
              className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3"
            >
              <div className="space-y-1">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="font-mono-num text-xs font-semibold">{r.local_date}</span>
                  <span className="rounded-md bg-[#F5F4F0] px-2 py-0.5 text-[11px] font-semibold uppercase">
                    Check-{r.check_type}
                  </span>
                  <StatusBadge value={r.mode} />
                  <StatusBadge value={r.status} />
                </div>
                <div className="font-mono-num text-sm font-medium">
                  {new Date(r.timestamp).toLocaleTimeString('id-ID', {
                    hour: '2-digit',
                    minute: '2-digit',
                    second: '2-digit',
                  })}
                  {r.distance_meters != null && (
                    <span className="text-xs text-[#6B6963]"> · {Math.round(r.distance_meters)} m</span>
                  )}
                  {r.late_minutes > 0 && (
                    <span className="text-xs text-[#B91C1C]"> · Telat {r.late_minutes}m</span>
                  )}
                </div>
                {r.reason && <p className="text-xs text-[#6B6963]">Alasan: {r.reason}</p>}
              </div>

              <div className="flex items-center gap-2">
                {r.photo_url && (
                  <button
                    type="button"
                    onClick={() => viewPhoto(r.photo_url!)}
                    className="inline-flex items-center gap-1.5 rounded-xl border border-[#E4E2DC] px-3 py-2 text-xs font-semibold hover:bg-[#F5F4F0]"
                  >
                    <Eye className="w-3.5 h-3.5" />
                    Selfie
                  </button>
                )}
                <button
                  type="button"
                  onClick={() => {
                    setCorrTarget(r);
                    setCorrTime('08:00');
                  }}
                  className="inline-flex items-center gap-1.5 rounded-xl border border-[#E4E2DC] px-3 py-2 text-xs font-semibold hover:bg-[#F5F4F0]"
                >
                  <FileEdit className="w-3.5 h-3.5" />
                  Koreksi
                </button>
              </div>
            </div>
          ))
        )}
      </div>

      {/* Selfie Preview Modal */}
      {photoPreview && (
        <div
          className="fixed inset-0 z-50 bg-[#111110]/70 flex items-center justify-center p-4"
          onClick={() => {
            URL.revokeObjectURL(photoPreview);
            setPhotoPreview(null);
          }}
        >
          <div className="bg-white rounded-2xl p-3 max-w-sm w-full" onClick={(e) => e.stopPropagation()}>
            <img src={photoPreview} alt="Selfie Absensi" className="w-full rounded-xl" />
            <button
              onClick={() => {
                URL.revokeObjectURL(photoPreview);
                setPhotoPreview(null);
              }}
              className="mt-3 w-full rounded-xl bg-[#111110] py-2.5 text-xs font-semibold text-white"
            >
              Tutup
            </button>
          </div>
        </div>
      )}

      {/* Correction Modal */}
      {corrTarget && (
        <div className="fixed inset-0 z-50 bg-[#111110]/60 flex items-center justify-center p-4">
          <form
            onSubmit={submitCorrection}
            className="bg-white rounded-2xl border border-[#E4E2DC] p-5 max-w-md w-full space-y-4"
          >
            <h2 className="text-base font-bold">
              Koreksi Check-{corrTarget.check_type.toUpperCase()} ({corrTarget.local_date})
            </h2>
            <div>
              <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1">
                Jam Seharusnya (WIB)
              </label>
              <input
                type="time"
                required
                value={corrTime}
                onChange={(e) => setCorrTime(e.target.value)}
                className="w-full rounded-xl border border-[#E4E2DC] px-3.5 py-2.5 text-sm"
              />
            </div>
            <div>
              <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1">
                Alasan Koreksi
              </label>
              <textarea
                rows={3}
                required
                value={corrReason}
                onChange={(e) => setCorrReason(e.target.value)}
                className="w-full rounded-xl border border-[#E4E2DC] px-3.5 py-2.5 text-sm"
              />
            </div>
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => setCorrTarget(null)}
                className="flex-1 rounded-xl border border-[#E4E2DC] py-2.5 text-xs font-semibold"
              >
                Batal
              </button>
              <button
                type="submit"
                className="flex-1 rounded-xl bg-[#111110] py-2.5 text-xs font-semibold text-white"
              >
                Kirim Pengajuan
              </button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
}
