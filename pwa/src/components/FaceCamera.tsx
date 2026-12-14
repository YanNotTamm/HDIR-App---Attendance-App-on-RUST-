import { useEffect, useRef, useState } from 'react';
import { Camera, RefreshCw, Upload } from 'lucide-react';
import { pulseElement } from '../lib/motion';

interface FaceCameraProps {
  onCapture: (primaryBase64: string, livenessBase64?: string) => void;
  captureLiveness?: boolean;
  label?: string;
}

export function FaceCamera({
  onCapture,
  captureLiveness = true,
  label = 'Ambil Selfie Wajah',
}: FaceCameraProps) {
  const videoRef = useRef<HTMLVideoElement | null>(null);
  const streamRef = useRef<MediaStream | null>(null);
  const btnRef = useRef<HTMLButtonElement | null>(null);
  const [preview, setPreview] = useState<string | null>(null);
  const [cameraError, setCameraError] = useState<string | null>(null);
  const [capturing, setCapturing] = useState(false);

  const startCamera = async () => {
    setCameraError(null);
    if (!navigator.mediaDevices?.getUserMedia) {
      setCameraError('Kamera tidak tersedia di browser ini. Gunakan unggah foto.');
      return;
    }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({
        video: { facingMode: 'user', width: { ideal: 640 }, height: { ideal: 480 } },
        audio: false,
      });
      streamRef.current = stream;
      if (videoRef.current) {
        videoRef.current.srcObject = stream;
      }
    } catch {
      setCameraError('Izin kamera ditolak atau kamera tidak ditemukan.');
    }
  };

  useEffect(() => {
    startCamera();
    return () => {
      streamRef.current?.getTracks().forEach((t) => t.stop());
    };
  }, []);

  const grabFrame = (): string | null => {
    const video = videoRef.current;
    if (!video || !video.videoWidth) return null;
    const canvas = document.createElement('canvas');
    const scale = Math.min(1, 640 / video.videoWidth);
    canvas.width = Math.round(video.videoWidth * scale);
    canvas.height = Math.round(video.videoHeight * scale);
    const ctx = canvas.getContext('2d');
    if (!ctx) return null;
    ctx.drawImage(video, 0, 0, canvas.width, canvas.height);
    return canvas.toDataURL('image/jpeg', 0.85);
  };

  const handleCapture = async () => {
    pulseElement(btnRef.current);
    const frame1 = grabFrame();
    if (!frame1) return;

    setCapturing(true);
    let frame2: string | undefined;
    if (captureLiveness) {
      await new Promise((r) => setTimeout(r, 450));
      frame2 = grabFrame() ?? undefined;
    }
    setCapturing(false);
    setPreview(frame1);
    onCapture(frame1, frame2);
  };

  const handleFileUpload = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      const result = typeof reader.result === 'string' ? reader.result : null;
      if (result) {
        setPreview(result);
        onCapture(result, undefined);
      }
    };
    reader.readAsDataURL(file);
  };

  return (
    <div className="space-y-3">
      <div className="relative overflow-hidden rounded-2xl border border-[#E4E2DC] bg-[#111110] aspect-[4/3] max-h-72 w-full">
        {preview ? (
          <img src={preview} alt="Preview selfie" className="h-full w-full object-cover" />
        ) : cameraError ? (
          <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-[#D6D4CE]">
            <p className="mb-3">{cameraError}</p>
            <label className="inline-flex cursor-pointer items-center gap-2 rounded-lg bg-[#F5F4F0] px-3.5 py-2 font-semibold text-[#111110]">
              <Upload className="w-4 h-4" />
              Pilih Foto dari Perangkat
              <input type="file" accept="image/jpeg,image/png,image/webp" className="hidden" onChange={handleFileUpload} />
            </label>
          </div>
        ) : (
          <>
            <video
              ref={videoRef}
              autoPlay
              playsInline
              muted
              className="h-full w-full object-cover -scale-x-100"
            />
            <div className="pointer-events-none absolute inset-0 flex items-center justify-center">
              <div className="h-44 w-36 rounded-full border-2 border-dashed border-[#F5F4F0]/65" />
            </div>
            <div className="pointer-events-none absolute bottom-2.5 left-3 rounded-md bg-[#111110]/70 px-2 py-1 text-[10px] font-medium uppercase tracking-widest text-[#F5F4F0]">
              {capturing ? 'Mengambil 2-frame liveness...' : 'Posisikan wajah di dalam oval'}
            </div>
          </>
        )}
      </div>

      <div className="flex items-center gap-2">
        {preview ? (
          <button
            type="button"
            onClick={() => {
              setPreview(null);
              if (!streamRef.current?.active) startCamera();
            }}
            className="flex-1 inline-flex items-center justify-center gap-2 rounded-xl border border-[#E4E2DC] bg-white px-4 py-3 text-sm font-semibold text-[#111110] active:scale-95 transition-transform"
          >
            <RefreshCw className="w-4 h-4" />
            Foto Ulang
          </button>
        ) : (
          <button
            ref={btnRef}
            type="button"
            disabled={!!cameraError || capturing}
            onClick={handleCapture}
            className="flex-1 inline-flex items-center justify-center gap-2 rounded-xl bg-[#111110] px-4 py-3 text-sm font-semibold text-[#F5F4F0] disabled:opacity-40"
          >
            <Camera className="w-4 h-4" />
            {capturing ? 'Memproses...' : label}
          </button>
        )}

        <label className="inline-flex cursor-pointer items-center justify-center gap-1.5 rounded-xl border border-[#E4E2DC] bg-white px-3.5 py-3 text-xs font-semibold text-[#6B6963] hover:text-[#111110]">
          <Upload className="w-4 h-4" />
          <span className="hidden sm:inline">Unggah</span>
          <input type="file" accept="image/jpeg,image/png,image/webp" className="hidden" onChange={handleFileUpload} />
        </label>
      </div>
    </div>
  );
}
