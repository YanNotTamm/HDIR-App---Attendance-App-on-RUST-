import { useEffect, useRef, useState } from 'react';
import { BellRing, CheckCheck } from 'lucide-react';
import { apiFetch } from '../lib/api';
import { useRealtime } from '../context/RealtimeContext';
import { useGsapReveal } from '../lib/motion';
import { NotificationItem } from '../types';

export function NotificationsPage() {
  const rootRef = useRef<HTMLDivElement>(null);
  const { refreshUnread, lastEventTick } = useRealtime();
  const [items, setItems] = useState<NotificationItem[]>([]);
  const [perm, setPerm] = useState<NotificationPermission>(
    'Notification' in window ? Notification.permission : 'denied'
  );

  useGsapReveal(rootRef, [items.length]);

  const load = () => {
    apiFetch<{ items: NotificationItem[] }>('/notifications')
      .then((res) => setItems(res.items))
      .catch(() => {});
  };

  useEffect(() => {
    load();
  }, [lastEventTick]);

  const markRead = async (id: number) => {
    await apiFetch(`/notifications/${id}/read`, { method: 'POST' });
    load();
    refreshUnread();
  };

  const markAllRead = async () => {
    await apiFetch('/notifications/read-all', { method: 'POST' });
    load();
    refreshUnread();
  };

  const enableBrowserNotifs = async () => {
    if (!('Notification' in window)) return;
    const p = await Notification.requestPermission();
    setPerm(p);
  };

  return (
    <div ref={rootRef} className="space-y-5">
      <div data-reveal className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
            Kotak Masuk Real-Time
          </p>
          <h1 className="text-2xl font-bold tracking-tight mt-0.5">Notifikasi</h1>
        </div>
        <div className="flex items-center gap-2">
          {perm === 'default' && (
            <button
              onClick={enableBrowserNotifs}
              className="inline-flex items-center gap-1.5 rounded-xl border border-[#E4E2DC] bg-white px-3 py-2 text-xs font-semibold"
            >
              <BellRing className="w-3.5 h-3.5" />
              Aktifkan Notifikasi Browser
            </button>
          )}
          <button
            onClick={markAllRead}
            className="inline-flex items-center gap-1.5 rounded-xl bg-[#111110] px-3 py-2 text-xs font-semibold text-white"
          >
            <CheckCheck className="w-3.5 h-3.5" />
            Tandai Semua Dibaca
          </button>
        </div>
      </div>

      <div className="space-y-2.5">
        {items.length === 0 ? (
          <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-8 text-center text-sm text-[#6B6963]">
            Belum ada notifikasi.
          </div>
        ) : (
          items.map((n) => (
            <div
              key={n.id}
              data-reveal
              onClick={() => !n.is_read && markRead(n.id)}
              className={`rounded-2xl border p-4 cursor-pointer transition-colors ${
                n.is_read
                  ? 'border-[#E4E2DC] bg-white text-[#6B6963]'
                  : 'border-[#111110] bg-white text-[#111110]'
              }`}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-sm font-semibold">{n.title}</span>
                <span className="font-mono-num text-[11px] text-[#6B6963]">
                  {new Date(n.created_at).toLocaleString('id-ID')}
                </span>
              </div>
              <p className="text-xs mt-1">{n.body}</p>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
