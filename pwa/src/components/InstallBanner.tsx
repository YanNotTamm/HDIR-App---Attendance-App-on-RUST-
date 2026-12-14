import { useEffect, useState } from 'react';
import { Download, X } from 'lucide-react';
import { BeforeInstallPromptEvent, isStandalonePwa } from '../lib/pwa';

export function InstallBanner() {
  const [promptEvent, setPromptEvent] = useState<BeforeInstallPromptEvent | null>(null);
  const [dismissed, setDismissed] = useState(false);

  useEffect(() => {
    if (isStandalonePwa()) return;
    const onBeforeInstall = (e: Event) => {
      e.preventDefault();
      setPromptEvent(e as BeforeInstallPromptEvent);
    };
    const onInstalled = () => setPromptEvent(null);
    window.addEventListener('beforeinstallprompt', onBeforeInstall);
    window.addEventListener('appinstalled', onInstalled);
    return () => {
      window.removeEventListener('beforeinstallprompt', onBeforeInstall);
      window.removeEventListener('appinstalled', onInstalled);
    };
  }, []);

  if (!promptEvent || dismissed) return null;

  const handleInstall = async () => {
    await promptEvent.prompt();
    const { outcome } = await promptEvent.userChoice;
    if (outcome === 'accepted') setPromptEvent(null);
  };

  return (
    <div className="mb-4 flex items-center justify-between gap-3 rounded-xl border border-[#E4E2DC] bg-white px-4 py-3">
      <div className="min-w-0">
        <div className="text-[10px] font-semibold uppercase tracking-widest text-[#6B6963]">
          Aplikasi PWA
        </div>
        <p className="text-sm font-medium text-[#111110] truncate">
          Pasang HDIR ke layar utama untuk akses cepat & offline.
        </p>
      </div>
      <div className="flex items-center gap-2 shrink-0">
        <button
          onClick={handleInstall}
          className="inline-flex items-center gap-1.5 rounded-lg bg-[#111110] px-3 py-2 text-xs font-semibold text-[#F5F4F0] active:scale-95 transition-transform"
        >
          <Download className="w-3.5 h-3.5" />
          Pasang
        </button>
        <button
          onClick={() => setDismissed(true)}
          aria-label="Tutup banner instalasi"
          className="p-1.5 text-[#6B6963] hover:text-[#111110]"
        >
          <X className="w-4 h-4" />
        </button>
      </div>
    </div>
  );
}
