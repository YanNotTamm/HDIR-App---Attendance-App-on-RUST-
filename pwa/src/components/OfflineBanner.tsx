import { useEffect, useState } from 'react';
import { RefreshCw, WifiOff } from 'lucide-react';
import { flushOfflineQueue, getQueuedAttendance } from '../lib/offlineQueue';

export function OfflineBanner({ onSynced }: { onSynced?: () => void }) {
  const [online, setOnline] = useState(navigator.onLine);
  const [queueCount, setQueueCount] = useState(0);
  const [syncing, setSyncing] = useState(false);

  const checkQueue = async () => {
    try {
      const items = await getQueuedAttendance();
      setQueueCount(items.length);
    } catch {
      setQueueCount(0);
    }
  };

  const handleSync = async () => {
    if (!navigator.onLine || syncing) return;
    setSyncing(true);
    try {
      const res = await flushOfflineQueue();
      await checkQueue();
      if (res.synced > 0 && onSynced) onSynced();
    } finally {
      setSyncing(false);
    }
  };

  useEffect(() => {
    checkQueue();
    const onOnline = () => {
      setOnline(true);
      handleSync();
    };
    const onOffline = () => setOnline(false);
    window.addEventListener('online', onOnline);
    window.addEventListener('offline', onOffline);
    const timer = setInterval(checkQueue, 5000);
    return () => {
      window.removeEventListener('online', onOnline);
      window.removeEventListener('offline', onOffline);
      clearInterval(timer);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  if (online && queueCount === 0) return null;

  return (
    <div className="mb-4 flex items-center justify-between gap-3 rounded-xl border border-[#FDE68A] bg-[#FEF3C7] px-4 py-2.5 text-[#92400E]">
      <div className="flex items-center gap-2.5 text-xs font-medium">
        <WifiOff className="w-4 h-4 shrink-0" />
        <span>
          {!online
            ? `Mode offline aktif.${queueCount > 0 ? ` ${queueCount} absen menunggu sinkronisasi.` : ''}`
            : `${queueCount} absen offline siap disinkronkan.`}
        </span>
      </div>
      {online && queueCount > 0 && (
        <button
          onClick={handleSync}
          disabled={syncing}
          className="inline-flex items-center gap-1 rounded-lg bg-[#92400E] px-2.5 py-1.5 text-xs font-semibold text-white"
        >
          <RefreshCw className={`w-3.5 h-3.5 ${syncing ? 'animate-spin' : ''}`} />
          Sinkronkan
        </button>
      )}
    </div>
  );
}
