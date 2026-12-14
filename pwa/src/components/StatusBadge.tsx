const STYLES: Record<string, string> = {
  approved: 'bg-[#DCFCE7] text-[#166534] border-[#BBF7D0]',
  normal: 'bg-[#DCFCE7] text-[#166534] border-[#BBF7D0]',
  active: 'bg-[#DCFCE7] text-[#166534] border-[#BBF7D0]',
  pending: 'bg-[#FEF3C7] text-[#B45309] border-[#FDE68A]',
  remote: 'bg-[#FEF3C7] text-[#B45309] border-[#FDE68A]',
  rejected: 'bg-[#FEE2E2] text-[#B91C1C] border-[#FECACA]',
  inactive: 'bg-[#F3F4F6] text-[#6B6963] border-[#E4E2DC]',
  cancelled: 'bg-[#F3F4F6] text-[#6B6963] border-[#E4E2DC]',
};

const LABELS: Record<string, string> = {
  approved: 'Disetujui',
  pending: 'Menunggu',
  rejected: 'Ditolak',
  normal: 'Di Kantor',
  remote: 'Jarak Jauh',
  active: 'Aktif',
  inactive: 'Nonaktif',
  cancelled: 'Dibatalkan',
};

export function StatusBadge({ value }: { value: string }) {
  const key = value.toLowerCase();
  const cls = STYLES[key] ?? 'bg-[#F5F4F0] text-[#111110] border-[#E4E2DC]';
  return (
    <span
      className={`inline-flex items-center px-2.5 py-0.5 rounded-full text-[11px] font-semibold tracking-wide border ${cls}`}
    >
      {LABELS[key] ?? value}
    </span>
  );
}
