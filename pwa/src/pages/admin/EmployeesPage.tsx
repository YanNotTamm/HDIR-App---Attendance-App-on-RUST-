import React, { useEffect, useRef, useState } from 'react';
import { UserPlus } from 'lucide-react';
import { apiFetch } from '../../lib/api';
import { useGsapReveal } from '../../lib/motion';
import { Department, Office, Shift, UserProfile } from '../../types';
import { StatusBadge } from '../../components/StatusBadge';

export function EmployeesPage() {
  const rootRef = useRef<HTMLDivElement>(null);
  const [users, setUsers] = useState<UserProfile[]>([]);
  const [offices, setOffices] = useState<Office[]>([]);
  const [departments, setDepartments] = useState<Department[]>([]);
  const [shifts, setShifts] = useState<Shift[]>([]);

  const [showForm, setShowForm] = useState(false);
  const [name, setName] = useState('');
  const [email, setEmail] = useState('');
  const [code, setCode] = useState('');
  const [password, setPassword] = useState('');
  const [role, setRole] = useState('employee');
  const [deptId, setDeptId] = useState<number | ''>('');
  const [officeId, setOfficeId] = useState<number | ''>('');
  const [shiftId, setShiftId] = useState<number | ''>('');
  const [msg, setMsg] = useState<string | null>(null);

  useGsapReveal(rootRef, [users.length]);

  const loadAll = () => {
    apiFetch<UserProfile[]>('/users').then(setUsers).catch(() => {});
    apiFetch<Office[]>('/offices').then(setOffices).catch(() => {});
    apiFetch<Department[]>('/departments').then(setDepartments).catch(() => {});
    apiFetch<Shift[]>('/shifts').then(setShifts).catch(() => {});
  };

  useEffect(() => {
    loadAll();
  }, []);

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    setMsg(null);
    try {
      await apiFetch('/users', {
        method: 'POST',
        body: JSON.stringify({
          name,
          email,
          employee_code: code,
          password,
          role,
          department_id: deptId || null,
          office_id: officeId || null,
          shift_id: shiftId || null,
        }),
      });
      setName('');
      setEmail('');
      setCode('');
      setPassword('');
      setShowForm(false);
      setMsg('Karyawan berhasil ditambahkan.');
      loadAll();
    } catch (err) {
      setMsg(err instanceof Error ? err.message : 'Gagal membuat karyawan');
    }
  };

  const toggleStatus = async (u: UserProfile) => {
    if (u.status === 'active') {
      await apiFetch(`/users/${u.id}`, { method: 'DELETE' });
    } else {
      await apiFetch(`/users/${u.id}`, {
        method: 'PUT',
        body: JSON.stringify({ status: 'active' }),
      });
    }
    loadAll();
  };

  return (
    <div ref={rootRef} className="space-y-5">
      <div data-reveal className="flex items-end justify-between gap-3">
        <div>
          <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
            Direktori SDM
          </p>
          <h1 className="text-2xl font-bold tracking-tight mt-0.5">Manajemen Karyawan</h1>
        </div>
        <button
          onClick={() => setShowForm((v) => !v)}
          className="inline-flex items-center gap-1.5 rounded-xl bg-[#111110] px-4 py-2.5 text-xs font-semibold text-white"
        >
          <UserPlus className="w-4 h-4" />
          Tambah Karyawan
        </button>
      </div>

      {msg && (
        <div className="rounded-xl border border-[#E4E2DC] bg-white px-4 py-2.5 text-xs font-medium">
          {msg}
        </div>
      )}

      {showForm && (
        <form
          onSubmit={handleCreate}
          className="rounded-2xl border border-[#E4E2DC] bg-white p-5 space-y-3"
        >
          <h2 className="text-sm font-bold">Karyawan Baru</h2>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <input required placeholder="Nama Lengkap" value={name} onChange={(e) => setName(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm" />
            <input required type="email" placeholder="Email" value={email} onChange={(e) => setEmail(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm" />
            <input required placeholder="Kode Karyawan (mis. EMP-002)" value={code} onChange={(e) => setCode(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm" />
            <input required minLength={8} type="password" placeholder="Password Awal (min 8)" value={password} onChange={(e) => setPassword(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm" />
            <select value={role} onChange={(e) => setRole(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm bg-white">
              <option value="employee">Employee</option>
              <option value="hr">HR</option>
              <option value="admin">Admin</option>
            </select>
            <select value={deptId} onChange={(e) => setDeptId(e.target.value ? Number(e.target.value) : '')} className="rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm bg-white">
              <option value="">-- Departemen --</option>
              {departments.map((d) => <option key={d.id} value={d.id}>{d.name}</option>)}
            </select>
            <select value={officeId} onChange={(e) => setOfficeId(e.target.value ? Number(e.target.value) : '')} className="rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm bg-white">
              <option value="">-- Kantor --</option>
              {offices.map((o) => <option key={o.id} value={o.id}>{o.name}</option>)}
            </select>
            <select value={shiftId} onChange={(e) => setShiftId(e.target.value ? Number(e.target.value) : '')} className="rounded-xl border border-[#E4E2DC] px-3 py-2.5 text-sm bg-white">
              <option value="">-- Shift --</option>
              {shifts.map((s) => <option key={s.id} value={s.id}>{s.name}</option>)}
            </select>
          </div>
          <button type="submit" className="rounded-xl bg-[#111110] px-5 py-2.5 text-xs font-semibold text-white">
            Simpan Karyawan
          </button>
        </form>
      )}

      <div className="space-y-2.5">
        {users.map((u) => (
          <div
            key={u.id}
            data-reveal
            className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
          >
            <div>
              <div className="flex items-center gap-2">
                <span className="font-semibold text-sm">{u.name}</span>
                <span className="font-mono-num text-xs text-[#6B6963]">{u.employee_code}</span>
                <StatusBadge value={u.status} />
              </div>
              <div className="text-xs text-[#6B6963] mt-0.5">
                {u.email} · {u.role.toUpperCase()} · {u.department_name ?? '-'} · {u.office_name ?? '-'} · {u.shift_name ?? '-'}
              </div>
            </div>
            <button
              onClick={() => toggleStatus(u)}
              className="rounded-xl border border-[#E4E2DC] px-3 py-2 text-xs font-semibold hover:bg-[#F5F4F0] shrink-0"
            >
              {u.status === 'active' ? 'Nonaktifkan' : 'Aktifkan'}
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}
