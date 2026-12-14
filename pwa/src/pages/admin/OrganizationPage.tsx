import React, { useEffect, useRef, useState } from 'react';
import { Trash2 } from 'lucide-react';
import { apiFetch } from '../../lib/api';
import { useGsapReveal } from '../../lib/motion';
import { Department, Holiday, LeaveType, Office, Shift } from '../../types';

export function OrganizationPage() {
  const rootRef = useRef<HTMLDivElement>(null);
  const [tab, setTab] = useState<'offices' | 'departments' | 'shifts' | 'holidays' | 'leave_types'>('offices');

  const [offices, setOffices] = useState<Office[]>([]);
  const [departments, setDepartments] = useState<Department[]>([]);
  const [shifts, setShifts] = useState<Shift[]>([]);
  const [holidays, setHolidays] = useState<Holiday[]>([]);
  const [leaveTypes, setLeaveTypes] = useState<LeaveType[]>([]);

  // Minimal forms
  const [offName, setOffName] = useState('');
  const [offLat, setOffLat] = useState('-6.2088');
  const [offLon, setOffLon] = useState('106.8456');
  const [offRad, setOffRad] = useState('150');

  const [deptName, setDeptName] = useState('');
  const [shiftName, setShiftName] = useState('');
  const [shiftStart, setShiftStart] = useState('08:00');
  const [shiftEnd, setShiftEnd] = useState('17:00');

  const [holDate, setHolDate] = useState('');
  const [holName, setHolName] = useState('');

  const [ltName, setLtName] = useState('');
  const [ltQuota, setLtQuota] = useState('12');

  useGsapReveal(rootRef, [tab]);

  const loadAll = () => {
    apiFetch<Office[]>('/offices').then(setOffices).catch(() => {});
    apiFetch<Department[]>('/departments').then(setDepartments).catch(() => {});
    apiFetch<Shift[]>('/shifts').then(setShifts).catch(() => {});
    apiFetch<Holiday[]>('/holidays').then(setHolidays).catch(() => {});
    apiFetch<LeaveType[]>('/leave/types').then(setLeaveTypes).catch(() => {});
  };

  useEffect(() => {
    loadAll();
  }, []);

  const addOffice = async (e: React.FormEvent) => {
    e.preventDefault();
    await apiFetch('/offices', {
      method: 'POST',
      body: JSON.stringify({
        name: offName,
        latitude: Number(offLat),
        longitude: Number(offLon),
        radius_meters: Number(offRad),
      }),
    });
    setOffName('');
    loadAll();
  };

  const addDepartment = async (e: React.FormEvent) => {
    e.preventDefault();
    await apiFetch('/departments', { method: 'POST', body: JSON.stringify({ name: deptName }) });
    setDeptName('');
    loadAll();
  };

  const addShift = async (e: React.FormEvent) => {
    e.preventDefault();
    await apiFetch('/shifts', {
      method: 'POST',
      body: JSON.stringify({ name: shiftName, start_time: shiftStart, end_time: shiftEnd }),
    });
    setShiftName('');
    loadAll();
  };

  const addHoliday = async (e: React.FormEvent) => {
    e.preventDefault();
    await apiFetch('/holidays', { method: 'POST', body: JSON.stringify({ date: holDate, name: holName }) });
    setHolDate('');
    setHolName('');
    loadAll();
  };

  const addLeaveType = async (e: React.FormEvent) => {
    e.preventDefault();
    await apiFetch('/leave/types', {
      method: 'POST',
      body: JSON.stringify({ name: ltName, default_annual_quota: Number(ltQuota) }),
    });
    setLtName('');
    loadAll();
  };

  return (
    <div ref={rootRef} className="space-y-5">
      <div data-reveal>
        <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
          Master Data Organisasi
        </p>
        <h1 className="text-2xl font-bold tracking-tight mt-0.5">Kantor, Shift, Hari Libur & Cuti</h1>
      </div>

      <div data-reveal className="flex flex-wrap gap-1.5 rounded-xl border border-[#E4E2DC] bg-white p-1 w-fit">
        {[
          { id: 'offices', label: 'Kantor' },
          { id: 'departments', label: 'Departemen' },
          { id: 'shifts', label: 'Shift Kerja' },
          { id: 'holidays', label: 'Hari Libur' },
          { id: 'leave_types', label: 'Jenis Cuti' },
        ].map((t) => (
          <button
            key={t.id}
            onClick={() => setTab(t.id as typeof tab)}
            className={`rounded-lg px-3.5 py-2 text-xs font-semibold ${
              tab === t.id ? 'bg-[#111110] text-white' : 'text-[#6B6963]'
            }`}
          >
            {t.label}
          </button>
        ))}
      </div>

      {tab === 'offices' && (
        <div className="space-y-4">
          <form onSubmit={addOffice} className="rounded-2xl border border-[#E4E2DC] bg-white p-5 grid grid-cols-1 sm:grid-cols-4 gap-3">
            <input required placeholder="Nama Kantor" value={offName} onChange={(e) => setOffName(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
            <input required type="number" step="any" placeholder="Latitude" value={offLat} onChange={(e) => setOffLat(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
            <input required type="number" step="any" placeholder="Longitude" value={offLon} onChange={(e) => setOffLon(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
            <div className="flex gap-2">
              <input required type="number" placeholder="Radius (m)" value={offRad} onChange={(e) => setOffRad(e.target.value)} className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
              <button type="submit" className="rounded-xl bg-[#111110] px-4 text-xs font-semibold text-white shrink-0">Tambah</button>
            </div>
          </form>
          {offices.map((o) => (
            <div key={o.id} className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex items-center justify-between">
              <div>
                <div className="font-semibold text-sm">{o.name}</div>
                <div className="font-mono-num text-xs text-[#6B6963]">{o.latitude}, {o.longitude} · Radius {o.radius_meters} m</div>
              </div>
              <button onClick={() => apiFetch(`/offices/${o.id}`, { method: 'DELETE' }).then(loadAll)} className="p-2 text-[#6B6963] hover:text-[#B91C1C]">
                <Trash2 className="w-4 h-4" />
              </button>
            </div>
          ))}
        </div>
      )}

      {tab === 'departments' && (
        <div className="space-y-4">
          <form onSubmit={addDepartment} className="rounded-2xl border border-[#E4E2DC] bg-white p-5 flex gap-2">
            <input required placeholder="Nama Departemen" value={deptName} onChange={(e) => setDeptName(e.target.value)} className="flex-1 rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
            <button type="submit" className="rounded-xl bg-[#111110] px-4 text-xs font-semibold text-white">Tambah</button>
          </form>
          {departments.map((d) => (
            <div key={d.id} className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex items-center justify-between">
              <span className="font-semibold text-sm">{d.name}</span>
              <button onClick={() => apiFetch(`/departments/${d.id}`, { method: 'DELETE' }).then(loadAll)} className="p-2 text-[#6B6963] hover:text-[#B91C1C]">
                <Trash2 className="w-4 h-4" />
              </button>
            </div>
          ))}
        </div>
      )}

      {tab === 'shifts' && (
        <div className="space-y-4">
          <form onSubmit={addShift} className="rounded-2xl border border-[#E4E2DC] bg-white p-5 grid grid-cols-1 sm:grid-cols-4 gap-3">
            <input required placeholder="Nama Shift" value={shiftName} onChange={(e) => setShiftName(e.target.value)} className="sm:col-span-2 rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
            <input required type="time" value={shiftStart} onChange={(e) => setShiftStart(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
            <div className="flex gap-2">
              <input required type="time" value={shiftEnd} onChange={(e) => setShiftEnd(e.target.value)} className="w-full rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
              <button type="submit" className="rounded-xl bg-[#111110] px-4 text-xs font-semibold text-white">Tambah</button>
            </div>
          </form>
          {shifts.map((s) => (
            <div key={s.id} className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex items-center justify-between">
              <div>
                <div className="font-semibold text-sm">{s.name}</div>
                <div className="font-mono-num text-xs text-[#6B6963]">{s.start_time}–{s.end_time} · Grace {s.grace_minutes}m · {s.timezone}</div>
              </div>
              <button onClick={() => apiFetch(`/shifts/${s.id}`, { method: 'DELETE' }).then(loadAll)} className="p-2 text-[#6B6963] hover:text-[#B91C1C]">
                <Trash2 className="w-4 h-4" />
              </button>
            </div>
          ))}
        </div>
      )}

      {tab === 'holidays' && (
        <div className="space-y-4">
          <form onSubmit={addHoliday} className="rounded-2xl border border-[#E4E2DC] bg-white p-5 flex flex-col sm:flex-row gap-2">
            <input required type="date" value={holDate} onChange={(e) => setHolDate(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
            <input required placeholder="Nama Hari Libur" value={holName} onChange={(e) => setHolName(e.target.value)} className="flex-1 rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
            <button type="submit" className="rounded-xl bg-[#111110] px-4 py-2 text-xs font-semibold text-white">Tambah</button>
          </form>
          {holidays.map((h) => (
            <div key={h.id} className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex items-center justify-between">
              <div>
                <span className="font-mono-num text-xs font-semibold mr-3">{h.date}</span>
                <span className="text-sm font-medium">{h.name}</span>
              </div>
              <button onClick={() => apiFetch(`/holidays/${h.id}`, { method: 'DELETE' }).then(loadAll)} className="p-2 text-[#6B6963] hover:text-[#B91C1C]">
                <Trash2 className="w-4 h-4" />
              </button>
            </div>
          ))}
        </div>
      )}

      {tab === 'leave_types' && (
        <div className="space-y-4">
          <form onSubmit={addLeaveType} className="rounded-2xl border border-[#E4E2DC] bg-white p-5 flex flex-col sm:flex-row gap-2">
            <input required placeholder="Nama Jenis Cuti" value={ltName} onChange={(e) => setLtName(e.target.value)} className="flex-1 rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
            <input required type="number" step="0.5" placeholder="Kuota Tahunan" value={ltQuota} onChange={(e) => setLtQuota(e.target.value)} className="w-36 rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
            <button type="submit" className="rounded-xl bg-[#111110] px-4 py-2 text-xs font-semibold text-white">Tambah</button>
          </form>
          {leaveTypes.map((lt) => (
            <div key={lt.id} className="rounded-2xl border border-[#E4E2DC] bg-white p-4 flex items-center justify-between">
              <span className="font-semibold text-sm">{lt.name}</span>
              <span className="font-mono-num text-xs text-[#6B6963]">{lt.default_annual_quota} hari/tahun</span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
