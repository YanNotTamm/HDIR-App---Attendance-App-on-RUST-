import { useEffect, useRef, useState } from 'react';
import { apiFetch } from '../../lib/api';
import { useAuth } from '../../context/AuthContext';
import { useGsapReveal } from '../../lib/motion';
import { AppSetting, AuditLogItem } from '../../types';

export function AuditSettingsPage() {
  const { user } = useAuth();
  const rootRef = useRef<HTMLDivElement>(null);
  const [settings, setSettings] = useState<Record<string, string>>({});
  const [logs, setLogs] = useState<AuditLogItem[]>([]);
  const [msg, setMsg] = useState<string | null>(null);

  useGsapReveal(rootRef, []);

  const load = () => {
    apiFetch<AppSetting[]>('/settings')
      .then((rows) => {
        const map: Record<string, string> = {};
        rows.forEach((r) => (map[r.key] = r.value));
        setSettings(map);
      })
      .catch(() => {});
    apiFetch<AuditLogItem[]>('/audit-logs?limit=50').then(setLogs).catch(() => {});
  };

  useEffect(() => {
    load();
  }, []);

  const saveSettings = async () => {
    setMsg(null);
    try {
      await apiFetch('/settings', {
        method: 'PUT',
        body: JSON.stringify({ settings }),
      });
      setMsg('Pengaturan sistem berhasil disimpan.');
      load();
    } catch (err) {
      setMsg(err instanceof Error ? err.message : 'Hanya Admin yang dapat mengubah pengaturan');
    }
  };

  return (
    <div ref={rootRef} className="space-y-6">
      <div data-reveal>
        <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
          Keamanan & Jejak Audit
        </p>
        <h1 className="text-2xl font-bold tracking-tight mt-0.5">Audit Log & Pengaturan</h1>
      </div>

      <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-bold">Kebijakan Absensi & Biometrik</h2>
          {user?.role === 'admin' && (
            <button
              onClick={saveSettings}
              className="rounded-xl bg-[#111110] px-4 py-2 text-xs font-semibold text-white"
            >
              Simpan Pengaturan
            </button>
          )}
        </div>

        {msg && <p className="text-xs font-medium">{msg}</p>}

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 text-sm">
          {[
            { key: 'enforce_device_binding', label: 'Wajibkan Device Binding saat Absen' },
            { key: 'require_face_on_checkin', label: 'Wajibkan Verifikasi Wajah Check-In' },
            { key: 'require_liveness', label: 'Wajibkan Liveness 2-Frame Anti-Spoof' },
          ].map((item) => (
            <label
              key={item.key}
              className="flex items-center justify-between rounded-xl border border-[#E4E2DC] p-3.5"
            >
              <span className="text-xs font-medium">{item.label}</span>
              <input
                type="checkbox"
                disabled={user?.role !== 'admin'}
                checked={settings[item.key] === 'true'}
                onChange={(e) =>
                  setSettings((prev) => ({ ...prev, [item.key]: e.target.checked ? 'true' : 'false' }))
                }
                className="h-4 w-4 accent-[#111110]"
              />
            </label>
          ))}
          <div className="rounded-xl border border-[#E4E2DC] p-3.5 flex items-center justify-between gap-3">
            <span className="text-xs font-medium">Ambang Batas Jarak Wajah (0.1–1.5)</span>
            <input
              type="text"
              disabled={user?.role !== 'admin'}
              value={settings.face_match_threshold ?? '0.45'}
              onChange={(e) =>
                setSettings((prev) => ({ ...prev, face_match_threshold: e.target.value }))
              }
              className="w-20 rounded-lg border border-[#E4E2DC] px-2 py-1 text-right font-mono-num text-xs"
            />
          </div>
        </div>
      </div>

      <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-3">
        <h2 className="text-sm font-bold">Audit Log Terbaru (50 Terakhir)</h2>
        <div className="divide-y divide-[#E4E2DC] text-xs">
          {logs.map((l) => (
            <div key={l.id} className="py-2.5 flex flex-wrap items-center justify-between gap-2">
              <div>
                <span className="font-mono-num font-semibold mr-2">{l.action}</span>
                <span className="text-[#6B6963]">
                  oleh {l.actor_name ?? `#${l.actor_id}`} · {l.entity} #{l.entity_id}
                </span>
              </div>
              <span className="font-mono-num text-[11px] text-[#6B6963]">
                {new Date(l.created_at).toLocaleString('id-ID')}
              </span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
