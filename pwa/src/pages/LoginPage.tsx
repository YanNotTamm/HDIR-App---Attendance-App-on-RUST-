import React, { useRef, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { ArrowRight, Lock, Mail } from 'lucide-react';
import { useAuth } from '../context/AuthContext';
import { useGsapReveal, pulseElement } from '../lib/motion';

export function LoginPage() {
  const { login } = useAuth();
  const navigate = useNavigate();
  const rootRef = useRef<HTMLDivElement>(null);
  const btnRef = useRef<HTMLButtonElement>(null);

  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  useGsapReveal(rootRef, []);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    pulseElement(btnRef.current);
    setError(null);
    setSubmitting(true);
    try {
      await login(email, password);
      navigate('/');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Gagal masuk');
    } finally {
      setSubmitting(false);
    }
  };

  const fillDemo = (e: string, p: string) => {
    setEmail(e);
    setPassword(p);
  };

  return (
    <div
      ref={rootRef}
      className="min-h-screen bg-[#F5F4F0] text-[#111110] flex flex-col justify-between px-5 py-8 sm:px-8"
    >
      <div data-reveal className="max-w-md w-full mx-auto flex items-center justify-between">
        <span className="text-xl font-bold tracking-tight">HDIR.</span>
        <span className="font-mono-num text-[11px] uppercase tracking-widest text-[#6B6963]">
          Rust + PWA
        </span>
      </div>

      <div className="max-w-md w-full mx-auto my-8">
        <div data-reveal className="mb-7">
          <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-2">
            Portal Kehadiran & HR
          </p>
          <h1 className="text-3xl font-bold tracking-tight leading-tight">
            Masuk ke ruang kerja Anda.
          </h1>
        </div>

        <form
          data-reveal
          onSubmit={handleSubmit}
          className="rounded-2xl border border-[#E4E2DC] bg-white p-6 space-y-4"
        >
          {error && (
            <div className="rounded-xl border border-[#FECACA] bg-[#FEE2E2] px-3.5 py-2.5 text-xs font-medium text-[#B91C1C]">
              {error}
            </div>
          )}

          <div>
            <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1.5">
              Email Kantor
            </label>
            <div className="relative">
              <Mail className="w-4 h-4 text-[#6B6963] absolute left-3.5 top-1/2 -translate-y-1/2" />
              <input
                type="email"
                required
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                placeholder="nama@hdir.local"
                className="w-full rounded-xl border border-[#E4E2DC] bg-[#F5F4F0]/50 pl-10 pr-4 py-3 text-sm outline-none focus:border-[#111110] focus:bg-white transition-colors"
              />
            </div>
          </div>

          <div>
            <label className="block text-[11px] font-semibold uppercase tracking-widest text-[#6B6963] mb-1.5">
              Kata Sandi
            </label>
            <div className="relative">
              <Lock className="w-4 h-4 text-[#6B6963] absolute left-3.5 top-1/2 -translate-y-1/2" />
              <input
                type="password"
                required
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="••••••••"
                className="w-full rounded-xl border border-[#E4E2DC] bg-[#F5F4F0]/50 pl-10 pr-4 py-3 text-sm outline-none focus:border-[#111110] focus:bg-white transition-colors"
              />
            </div>
          </div>

          <button
            ref={btnRef}
            type="submit"
            disabled={submitting}
            className="w-full inline-flex items-center justify-center gap-2 rounded-xl bg-[#111110] px-4 py-3.5 text-sm font-semibold text-[#F5F4F0] disabled:opacity-50"
          >
            {submitting ? 'Memverifikasi...' : 'Masuk Sekarang'}
            <ArrowRight className="w-4 h-4" />
          </button>
        </form>

        <div data-reveal className="mt-5 rounded-2xl border border-[#E4E2DC] bg-white p-4">
          <div className="text-[10px] font-semibold uppercase tracking-widest text-[#6B6963] mb-2.5">
            Akun Demo Lokal
          </div>
          <div className="grid grid-cols-3 gap-2">
            {[
              { label: 'Karyawan', e: 'employee@hdir.local', p: 'Employee123!' },
              { label: 'HR Manager', e: 'hr@hdir.local', p: 'Hr123456!' },
              { label: 'Admin', e: 'admin@hdir.local', p: 'Admin123!' },
            ].map((d) => (
              <button
                key={d.label}
                type="button"
                onClick={() => fillDemo(d.e, d.p)}
                className="rounded-lg border border-[#E4E2DC] px-2.5 py-2 text-xs font-semibold text-[#111110] hover:bg-[#F5F4F0] transition-colors"
              >
                {d.label}
              </button>
            ))}
          </div>
        </div>
      </div>

      <div data-reveal className="max-w-md w-full mx-auto text-[11px] text-[#6B6963] flex justify-between">
        <span>Geofencing · Face Verification</span>
        <span>Offline Queue Ready</span>
      </div>
    </div>
  );
}
