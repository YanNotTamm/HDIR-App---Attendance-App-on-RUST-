const DEVICE_UID_KEY = 'hdir_device_uid';

export function getDeviceUid(): string {
  let uid = localStorage.getItem(DEVICE_UID_KEY);
  if (!uid) {
    uid = typeof crypto?.randomUUID === 'function'
      ? `pwa-${crypto.randomUUID()}`
      : `pwa-${Date.now()}-${Math.random().toString(36).slice(2, 10)}`;
    localStorage.setItem(DEVICE_UID_KEY, uid);
  }
  return uid;
}

export function getDeviceMetadata() {
  const ua = navigator.userAgent;
  const platform = /Android/i.test(ua)
    ? 'Android PWA'
    : /iPhone|iPad|iPod/i.test(ua)
    ? 'iOS PWA'
    : 'Desktop Browser';
  return {
    device_uid: getDeviceUid(),
    device_name: `${platform} (${navigator.language || 'id'})`,
    platform,
  };
}
