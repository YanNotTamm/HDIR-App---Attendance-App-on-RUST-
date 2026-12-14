import { apiFetch } from './api';

export interface QueuedAttendancePayload {
  id?: number;
  check_type: 'in' | 'out';
  latitude: number;
  longitude: number;
  photo_base64?: string;
  liveness_frame_base64?: string;
  reason?: string;
  device_uid: string;
  offline_timestamp: string;
}

const DB_NAME = 'hdir_offline_db';
const STORE_NAME = 'attendance_queue';

function openDb(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(DB_NAME, 1);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains(STORE_NAME)) {
        db.createObjectStore(STORE_NAME, { keyPath: 'id', autoIncrement: true });
      }
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

export async function enqueueAttendance(item: QueuedAttendancePayload): Promise<void> {
  const db = await openDb();
  await new Promise<void>((resolve, reject) => {
    const tx = db.transaction(STORE_NAME, 'readwrite');
    tx.objectStore(STORE_NAME).add(item);
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
  });
}

export async function getQueuedAttendance(): Promise<QueuedAttendancePayload[]> {
  const db = await openDb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE_NAME, 'readonly');
    const req = tx.objectStore(STORE_NAME).getAll();
    req.onsuccess = () => resolve(req.result as QueuedAttendancePayload[]);
    req.onerror = () => reject(req.error);
  });
}

async function removeQueuedItem(id: number): Promise<void> {
  const db = await openDb();
  await new Promise<void>((resolve, reject) => {
    const tx = db.transaction(STORE_NAME, 'readwrite');
    tx.objectStore(STORE_NAME).delete(id);
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
  });
}

export async function flushOfflineQueue(): Promise<{ synced: number; failed: number }> {
  if (!navigator.onLine) return { synced: 0, failed: 0 };
  const items = await getQueuedAttendance();
  let synced = 0;
  let failed = 0;

  for (const item of items) {
    try {
      await apiFetch('/attendance/check', {
        method: 'POST',
        body: JSON.stringify({
          check_type: item.check_type,
          latitude: item.latitude,
          longitude: item.longitude,
          photo_base64: item.photo_base64,
          liveness_frame_base64: item.liveness_frame_base64,
          reason: item.reason,
          device_uid: item.device_uid,
          offline_synced: true,
          offline_timestamp: item.offline_timestamp,
        }),
      });
      if (item.id !== undefined) await removeQueuedItem(item.id);
      synced++;
    } catch {
      failed++;
    }
  }
  return { synced, failed };
}
