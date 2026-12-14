import React, { createContext, useCallback, useContext, useEffect, useState } from 'react';
import { apiFetch, getTokens } from '../lib/api';
import { showBrowserNotification } from '../lib/pwa';
import { useAuth } from './AuthContext';

interface ToastMessage {
  id: number;
  title: string;
  body: string;
}

interface RealtimeContextValue {
  unreadCount: number;
  refreshUnread: () => Promise<void>;
  lastEventTick: number;
}

const RealtimeContext = createContext<RealtimeContextValue>({
  unreadCount: 0,
  refreshUnread: async () => {},
  lastEventTick: 0,
});

export function RealtimeProvider({ children }: { children: React.ReactNode }) {
  const { user } = useAuth();
  const [unreadCount, setUnreadCount] = useState(0);
  const [lastEventTick, setLastEventTick] = useState(0);
  const [toasts, setToasts] = useState<ToastMessage[]>([]);

  const pushToast = useCallback((title: string, body: string) => {
    const id = Date.now();
    setToasts((prev) => [...prev.slice(-2), { id, title, body }]);
    setTimeout(() => {
      setToasts((prev) => prev.filter((t) => t.id !== id));
    }, 4500);
  }, []);

  const refreshUnread = useCallback(async () => {
    if (!user) return;
    try {
      const res = await apiFetch<{ unread_count: number }>('/notifications');
      setUnreadCount(res.unread_count);
    } catch {
      // ignore when offline
    }
  }, [user]);

  useEffect(() => {
    if (!user) {
      setUnreadCount(0);
      return;
    }
    refreshUnread();

    const { access } = getTokens();
    if (!access) return;

    const es = new EventSource(`/api/v1/events/stream?token=${encodeURIComponent(access)}`);
    const handleEvent = (e: MessageEvent) => {
      setLastEventTick((t) => t + 1);
      try {
        const parsed = JSON.parse(e.data);
        if (parsed.event_type === 'notification' && parsed.payload) {
          setUnreadCount((c) => c + 1);
          pushToast(parsed.payload.title, parsed.payload.body);
          showBrowserNotification(parsed.payload.title, parsed.payload.body);
        }
      } catch {
        // ignore keepalive/malformed payload
      }
    };

    es.addEventListener('notification', handleEvent);
    es.addEventListener('attendance_created', handleEvent);
    es.addEventListener('approval_updated', handleEvent);
    es.addEventListener('leave_created', handleEvent);

    return () => {
      es.close();
    };
  }, [user, refreshUnread, pushToast]);

  return (
    <RealtimeContext.Provider value={{ unreadCount, refreshUnread, lastEventTick }}>
      {children}
      {toasts.length > 0 && (
        <div className="fixed top-3 right-3 z-50 flex flex-col gap-2 max-w-xs w-[calc(100%-1.5rem)] pointer-events-none">
          {toasts.map((t) => (
            <div
              key={t.id}
              className="pointer-events-auto bg-[#111110] text-[#F5F4F0] border border-[#2C2C29] rounded-xl px-4 py-3 shadow-sm"
            >
              <div className="text-[10px] uppercase tracking-widest text-[#A8A6A0] mb-0.5">
                Live Update
              </div>
              <div className="text-sm font-semibold">{t.title}</div>
              <div className="text-xs text-[#D6D4CE] mt-0.5">{t.body}</div>
            </div>
          ))}
        </div>
      )}
    </RealtimeContext.Provider>
  );
}

export function useRealtime() {
  return useContext(RealtimeContext);
}
