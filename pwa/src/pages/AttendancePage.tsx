import { useEffect, useRef, useState } from 'react';
import { CheckCircle2, MapPin, Navigation, WifiOff } from 'lucide-react';
import { useAuth } from '../context/AuthContext';
import { apiFetch } from '../lib/api';
import { getDeviceUid } from '../lib/device';
import { getCurrentPosition, GpsPosition, haversineMeters } from '../lib/geo';
import { pulseElement, useGsapReveal } from '../lib/motion';
import { enqueueAttendance } from '../lib/offlineQueue';
import { FaceCamera } from '../components/FaceCamera';
import { StatusBadge } from '../components/StatusBadge';
import { TodayAttendance } from '../types';

export function AttendancePage() {
  const { user } = useAuth();
  const rootRef = useRef<HTMLDivElement>(null);
  const submitBtnRef = useRef<HTMLButtonElement>(null);

  const [today, setToday] = useState<TodayAttendance | null>(null);
  const [gps, setGps] = useState<GpsPosition | null>(null);
  const [gpsErr, setGpsErr] = useState<string | null>(null);
  const [loadingGps, setLoadingGps] = useState(false);

  const [photo, setPhoto] = useState<string | null>(null);
  const [livenessPhoto, setLivenessPhoto] = useState<string | undefined>(undefined);
  const [reason, setReason] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [feedback, setFeedback] = useState<{ type: 'ok' | 'err'; text: string } | null>(null);

  useGsapReveal(rootRef, []);

  const loadToday = () => {
    apiFetch<TodayAttendance>('/attendance/today').then(setToday).catch(() => {});
  };

  const refreshGps = async () => {
    setLoadingGps(true);
    setGpsErr(null);
    try {
      const pos = await getCurrentPosition();
      setGps(pos);
    } catch (e) {
      setGpsErr(e instanceof Error ? e.message : 'GPS gagal');
    } finally {
      setLoadingGps(false);
    }
  };

  useEffect(() => {
    loadToday();
    refreshGps();
  }, []);

  const nextCheckType: 'in' | 'out' = today?.checked_in ? 'out' : 'in';
  const distanceMeters =
    gps && user?.office_latitude != null && user?.office_longitude != null
      ? haversineMeters(gps.latitude, gps.longitude, user.office_latitude, user.office_longitude)
      : null;

  const isInsideRadius =
    distanceMeters != null &&
    user?.office_radius_meters != null &&
    distanceMeters <= user.office_radius_meters;

  const isRemote = !isInsideRadius;

  const handleSubmit = async () => {
    pulseElement(submitBtnRef.current);
    setFeedback(null);

    if (!gps) {
      setFeedback({ type: 'err', text: 'Koordinat GPS belum tersedia. Tekan Segarkan GPS.' });
      return;
    }
    if (nextCheckType === 'in' && !photo) {
      setFeedback({ type: 'err', text: 'Silakan ambil foto selfie wajah terlebih dahulu.' });
      return;
    }
    if (isRemote && !reason.trim()) {
      setFeedback({
        type: 'err',
        text: 'Anda berada di luar radius kantor. Isi alasan absen jarak jauh.',
      });
      return;
    }

    const payload = {
      check_type: nextCheckType,
      latitude: gps.latitude,
      longitude: gps.longitude,
      photo_base64: photo ?? undefined,
      liveness_frame_base64: livenessPhoto,
      reason: isRemote ? reason.trim() : undefined,
      device_uid: getDeviceUid(),
    };

    setSubmitting(true);
    try {
      if (!navigator.onLine) {
        await enqueueAttendance({
          ...payload,
          offline_timestamp: new Date().toISOString(),
        });
        setFeedback({
          type: 'ok',
          text: 'Koneksi offline: absen disimpan ke antrean lokal & akan otomatis dikirim saat online.',
        });
        return;
      }

      const res = await apiFetch<{
        mode: string;
        status: string;
        distance_meters: number | null;
      }>('/attendance/check', {
        method: 'POST',
        body: JSON.stringify(payload),
      });

      setFeedback({
        type: 'ok',
        text:
          res.mode === 'normal'
            ? `Check-${nextCheckType.toUpperCase()} berhasil (Di Kantor, ${Math.round(
                res.distance_meters ?? 0
              )} m).`
            : `Check-${nextCheckType.toUpperCase()} Jarak Jauh tercatat — menunggu persetujuan HR.`,
      });
      setPhoto(null);
      setLivenessPhoto(undefined);
      setReason('');
      loadToday();
    } catch (err) {
      if (!navigator.onLine) {
        await enqueueAttendance({
          ...payload,
          offline_timestamp: new Date().toISOString(),
        });
        setFeedback({
          type: 'ok',
          text: 'Jaringan terputus: absen masuk ke antrean offline.',
        });
      } else {
        setFeedback({
          type: 'err',
          text: err instanceof Error ? err.message : 'Gagal mengirim absensi',
        });
      }
    } finally {
      setSubmitting(false);
    }
  };

  const completedBoth = today?.checked_in && today?.checked_out;

  return (
    <div ref={rootRef} className="space-y-5">
      <div data-reveal className="flex items-end justify-between">
        <div>
          <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
            Geofence & Biometrik
          </p>
          <h1 className="text-2xl font-bold tracking-tight mt-0.5">Absensi Harian</h1>
        </div>
        {today && (
          <StatusBadge value={completedBoth ? 'approved' : today.checked_in ? 'remote' : 'pending'} />
        )}
      </div>

      {/* GPS Card */}
      <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-3">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2 text-sm font-semibold">
            <MapPin className="w-4 h-4" />
            <span>Status Lokasi GPS</span>
          </div>
          <button
            type="button"
            onClick={refreshGps}
            disabled={loadingGps}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#E4E2DC] px-3 py-1.5 text-xs font-semibold hover:bg-[#F5F4F0]"
          >
            <Navigation className={`w-3.5 h-3.5 ${loadingGps ? 'animate-pulse' : ''}`} />
            {loadingGps ? 'Mencari...' : 'Segarkan GPS'}
          </button>
        </div>

        {gpsErr ? (
          <p className="text-xs text-[#B91C1C] font-medium">{gpsErr}</p>
        ) : gps ? (
          <div className="grid grid-cols-2 sm:grid-cols-3 gap-3 pt-1">
            <div>
              <div className="text-[10px] uppercase tracking-widest text-[#6B6963]">Koordinat</div>
              <div className="font-mono-num text-xs font-medium mt-0.5">
                {gps.latitude.toFixed(5)}, {gps.longitude.toFixed(5)}
              </div>
            </div>
            <div>
              <div className="text-[10px] uppercase tracking-widest text-[#6B6963]">Jarak Kantor</div>
              <div className="font-mono-num text-xs font-semibold mt-0.5">
                {distanceMeters != null ? `${distanceMeters} meter` : '-'}
              </div>
            </div>
            <div>
              <div className="text-[10px] uppercase tracking-widest text-[#6B6963]">Mode Terdeteksi</div>
              <div className="mt-0.5">
                <StatusBadge value={isInsideRadius ? 'normal' : 'remote'} />
              </div>
            </div>
          </div>
        ) : (
          <p className="text-xs text-[#6B6963]">Mengambil posisi GPS...</p>
        )}
      </div>

      {completedBoth ? (
        <div
          data-reveal
          className="rounded-2xl border border-[#BBF7D0] bg-[#DCFCE7] p-6 text-[#166534] flex items-center gap-3"
        >
          <CheckCircle2 className="w-6 h-6 shrink-0" />
          <div>
            <div className="font-semibold text-sm">Absensi hari ini sudah lengkap</div>
            <p className="text-xs mt-0.5">Anda telah melakukan check-in dan check-out hari ini.</p>
          </div>
        </div>
      ) : (
        <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-4">
          <div className="flex items-center justify-between">
            <h2 className="text-base font-semibold">
              {nextCheckType === 'in' ? 'Check-In Masuk' : 'Check-Out Pulang'}
            </h2>
            {!navigator.onLine && (
              <span className="inline-flex items-center gap-1 text-xs font-medium text-[#B45309]">
                <WifiOff className="w-3.5 h-3.5" /> Offline Queue
              </span>
            )}
          </div>

          <FaceCamera
            label={nextCheckType === 'in' ? 'Ambil Selfie Check-In' : 'Ambil Selfie (Opsional)'}
            onCapture={(p, l) => {
              setPhoto(p);
              setLivenessPhoto(l);
            }}
          />

          {isRemote && (
            <div>
              <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1.5">
                Alasan Absen Jarak Jauh (Wajib)
              </label>
              <textarea
                rows={2}
                value={reason}
                onChange={(e) => setReason(e.target.value)}
                placeholder="Mis. WFH terjadwal atau kunjungan klien..."
                className="w-full rounded-xl border border-[#E4E2DC] bg-[#F5F4F0]/50 px-3.5 py-2.5 text-sm outline-none focus:border-[#111110]"
              />
            </div>
          )}

          {feedback && (
            <div
              className={`rounded-xl border px-3.5 py-2.5 text-xs font-medium ${
                feedback.type === 'ok'
                  ? 'border-[#BBF7D0] bg-[#DCFCE7] text-[#166534]'
                  : 'border-[#FECACA] bg-[#FEE2E2] text-[#B91C1C]'
              }`}
            >
              {feedback.text}
            </div>
          )}

          <button
            ref={submitBtnRef}
            type="button"
            disabled={submitting}
            onClick={handleSubmit}
            className="w-full rounded-xl bg-[#111110] px-4 py-3.5 text-sm font-semibold text-[#F5F4F0] disabled:opacity-50"
          >
            {submitting
              ? 'Mengirim Absensi...'
              : nextCheckType === 'in'
              ? 'Konfirmasi Check-In'
              : 'Konfirmasi Check-Out'}
          </button>
        </div>
      )}
    </div>
  );
}
