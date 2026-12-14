import { useEffect, useRef, useState } from 'react';
import { Download } from 'lucide-react';
import { apiFetch, downloadAuthenticatedCsv } from '../../lib/api';
import { useGsapReveal } from '../../lib/motion';
import { Department, ReportRow } from '../../types';
import { StatusBadge } from '../../components/StatusBadge';

export function ReportsPage() {
  const rootRef = useRef<HTMLDivElement>(null);
  const [from, setFrom] = useState(() =>
    new Date(Date.now() - 30 * 86400_000).toISOString().slice(0, 10)
  );
  const [to, setTo] = useState(() => new Date().toISOString().slice(0, 10));
  const [deptId, setDeptId] = useState<string>('');
  const [departments, setDepartments] = useState<Department[]>([]);
  const [rows, setRows] = useState<ReportRow[]>([]);

  useGsapReveal(rootRef, [rows.length]);

  const queryStr = () => {
    const p = new URLSearchParams({ from, to });
    if (deptId) p.set('department_id', deptId);
    return p.toString();
  };

  const load = () => {
    apiFetch<ReportRow[]>(`/reports/attendance?${queryStr()}`).then(setRows).catch(() => {});
  };

  useEffect(() => {
    apiFetch<Department[]>('/departments').then(setDepartments).catch(() => {});
    load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <div ref={rootRef} className="space-y-5">
      <div data-reveal className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <p className="text-[11px] font-semibold uppercase tracking-widest text-[#6B6963]">
            Rekapitulasi & Payroll Export
          </p>
          <h1 className="text-2xl font-bold tracking-tight mt-0.5">Laporan Kehadiran</h1>
        </div>
        <button
          onClick={() =>
            downloadAuthenticatedCsv(
              `/reports/attendance/export?${queryStr()}`,
              `laporan-absensi-${from}-${to}.csv`
            )
          }
          className="inline-flex items-center gap-1.5 rounded-xl bg-[#111110] px-4 py-2.5 text-xs font-semibold text-white"
        >
          <Download className="w-4 h-4" />
          Ekspor CSV
        </button>
      </div>

      <div data-reveal className="rounded-2xl border border-[#E4E2DC] bg-white p-4 grid grid-cols-1 sm:grid-cols-4 gap-3">
        <input type="date" value={from} onChange={(e) => setFrom(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
        <input type="date" value={to} onChange={(e) => setTo(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm" />
        <select value={deptId} onChange={(e) => setDeptId(e.target.value)} className="rounded-xl border border-[#E4E2DC] px-3 py-2 text-sm bg-white">
          <option value="">Semua Departemen</option>
          {departments.map((d) => <option key={d.id} value={d.id}>{d.name}</option>)}
        </select>
        <button onClick={load} className="rounded-xl border border-[#111110] px-4 py-2 text-xs font-semibold hover:bg-[#111110] hover:text-white transition-colors">
          Terapkan Filter
        </button>
      </div>

      <div data-reveal className="overflow-x-auto rounded-2xl border border-[#E4E2DC] bg-white">
        <table className="w-full text-left text-xs">
          <thead className="border-b border-[#E4E2DC] bg-[#F5F4F0] text-[10px] uppercase tracking-widest text-[#6B6963]">
            <tr>
              <th className="px-4 py-3">Tanggal</th>
              <th className="px-4 py-3">Karyawan</th>
              <th className="px-4 py-3">Mode</th>
              <th className="px-4 py-3">Status</th>
              <th className="px-4 py-3 text-right">Kerja</th>
              <th className="px-4 py-3 text-right">Telat</th>
              <th className="px-4 py-3 text-right">Lembur</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-[#E4E2DC]">
            {rows.map((r, i) => (
              <tr key={`${r.date}-${r.user_id}-${i}`}>
                <td className="px-4 py-3 font-mono-num">{r.date}</td>
                <td className="px-4 py-3 font-medium">
                  {r.user_name} <span className="text-[#6B6963] font-mono-num">({r.employee_code})</span>
                </td>
                <td className="px-4 py-3"><StatusBadge value={r.mode} /></td>
                <td className="px-4 py-3"><StatusBadge value={r.status} /></td>
                <td className="px-4 py-3 text-right font-mono-num">{r.work_minutes}m</td>
                <td className="px-4 py-3 text-right font-mono-num">{r.late_minutes}m</td>
                <td className="px-4 py-3 text-right font-mono-num">{r.approved_overtime_minutes}m</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
