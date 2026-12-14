import React from 'react';
import { NavLink, useNavigate } from 'react-router-dom';
import {
  Bell,
  Building2,
  CalendarClock,
  CheckSquare,
  Clock,
  FileBarChart2,
  History,
  Home,
  LayoutDashboard,
  LogOut,
  ShieldCheck,
  User,
  Users,
} from 'lucide-react';
import { useAuth } from '../context/AuthContext';
import { useRealtime } from '../context/RealtimeContext';
import { InstallBanner } from './InstallBanner';
import { OfflineBanner } from './OfflineBanner';

interface NavItem {
  to: string;
  label: string;
  icon: React.ComponentType<{ className?: string }>;
  badge?: number;
}

export function Layout({ children }: { children: React.ReactNode }) {
  const { user, logout } = useAuth();
  const { unreadCount } = useRealtime();
  const navigate = useNavigate();

  const isHr = user?.role === 'hr' || user?.role === 'admin';

  const employeeNav: NavItem[] = [
    { to: '/', label: 'Beranda', icon: Home },
    { to: '/attendance', label: 'Absen', icon: Clock },
    { to: '/requests', label: 'Pengajuan', icon: CalendarClock },
    { to: '/history', label: 'Riwayat', icon: History },
    { to: '/profile', label: 'Profil', icon: User },
  ];

  const adminNav: NavItem[] = [
    { to: '/admin', label: 'Portal HR', icon: LayoutDashboard },
    { to: '/admin/approvals', label: 'Persetujuan', icon: CheckSquare },
    { to: '/admin/employees', label: 'Karyawan', icon: Users },
    { to: '/admin/organization', label: 'Organisasi', icon: Building2 },
    { to: '/admin/reports', label: 'Laporan', icon: FileBarChart2 },
    { to: '/admin/settings', label: 'Audit & Sistem', icon: ShieldCheck },
  ];

  const handleLogout = async () => {
    await logout();
    navigate('/login');
  };

  return (
    <div className="min-h-screen bg-[#F5F4F0] text-[#111110] md:flex">
      {/* Desktop Sidebar */}
      <aside className="hidden md:flex md:w-64 md:flex-col md:fixed md:inset-y-0 border-r border-[#E4E2DC] bg-white">
        <div className="px-6 py-5 border-b border-[#E4E2DC]">
          <div className="flex items-center justify-between">
            <span className="text-lg font-bold tracking-tight">HDIR.</span>
            <span className="font-mono-num text-[10px] uppercase tracking-widest px-2 py-0.5 rounded-full border border-[#E4E2DC] text-[#6B6963]">
              {user?.role}
            </span>
          </div>
          <p className="mt-1 text-xs text-[#6B6963] truncate">{user?.name}</p>
        </div>

        <nav className="flex-1 overflow-y-auto px-3 py-4 space-y-6">
          <div>
            <div className="px-3 mb-2 text-[10px] font-semibold uppercase tracking-widest text-[#6B6963]">
              Karyawan
            </div>
            <div className="space-y-1">
              {employeeNav.map((item) => (
                <NavLink
                  key={item.to}
                  to={item.to}
                  end={item.to === '/'}
                  className={({ isActive }) =>
                    `flex items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium transition-colors ${
                      isActive
                        ? 'bg-[#111110] text-[#F5F4F0]'
                        : 'text-[#6B6963] hover:bg-[#F5F4F0] hover:text-[#111110]'
                    }`
                  }
                >
                  <item.icon className="w-4 h-4 shrink-0" />
                  <span>{item.label}</span>
                </NavLink>
              ))}
              <NavLink
                to="/notifications"
                className={({ isActive }) =>
                  `flex items-center justify-between rounded-xl px-3 py-2.5 text-sm font-medium transition-colors ${
                    isActive
                      ? 'bg-[#111110] text-[#F5F4F0]'
                      : 'text-[#6B6963] hover:bg-[#F5F4F0] hover:text-[#111110]'
                  }`
                }
              >
                <span className="flex items-center gap-3">
                  <Bell className="w-4 h-4 shrink-0" />
                  Notifikasi
                </span>
                {unreadCount > 0 && (
                  <span className="font-mono-num rounded-full bg-[#B91C1C] px-2 py-0.5 text-[10px] font-semibold text-white">
                    {unreadCount}
                  </span>
                )}
              </NavLink>
            </div>
          </div>

          {isHr && (
            <div>
              <div className="px-3 mb-2 text-[10px] font-semibold uppercase tracking-widest text-[#6B6963]">
                Manajemen HR
              </div>
              <div className="space-y-1">
                {adminNav.map((item) => (
                  <NavLink
                    key={item.to}
                    to={item.to}
                    end={item.to === '/admin'}
                    className={({ isActive }) =>
                      `flex items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium transition-colors ${
                        isActive
                          ? 'bg-[#111110] text-[#F5F4F0]'
                          : 'text-[#6B6963] hover:bg-[#F5F4F0] hover:text-[#111110]'
                      }`
                    }
                  >
                    <item.icon className="w-4 h-4 shrink-0" />
                    <span>{item.label}</span>
                  </NavLink>
                ))}
              </div>
            </div>
          )}
        </nav>

        <div className="p-3 border-t border-[#E4E2DC]">
          <button
            onClick={handleLogout}
            className="w-full flex items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium text-[#6B6963] hover:bg-[#FEE2E2] hover:text-[#B91C1C] transition-colors"
          >
            <LogOut className="w-4 h-4" />
            Keluar
          </button>
        </div>
      </aside>

      {/* Main Content Area */}
      <div className="flex-1 md:pl-64 flex flex-col min-h-screen">
        {/* Mobile Top Bar */}
        <header className="sticky top-0 z-30 flex md:hidden items-center justify-between border-b border-[#E4E2DC] bg-[#F5F4F0]/95 backdrop-blur-sm px-4 py-3">
          <div className="flex items-center gap-2.5">
            <span className="text-base font-bold tracking-tight">HDIR.</span>
            <span className="text-xs text-[#6B6963] truncate max-w-[160px]">{user?.name}</span>
          </div>
          <div className="flex items-center gap-1.5">
            {isHr && (
              <NavLink
                to="/admin"
                className="rounded-lg border border-[#E4E2DC] bg-white px-2.5 py-1.5 text-xs font-semibold text-[#111110]"
              >
                HR
              </NavLink>
            )}
            <NavLink
              to="/notifications"
              className="relative rounded-lg border border-[#E4E2DC] bg-white p-2 text-[#111110]"
              aria-label="Notifikasi"
            >
              <Bell className="w-4 h-4" />
              {unreadCount > 0 && (
                <span className="absolute -top-1 -right-1 h-4 min-w-4 rounded-full bg-[#B91C1C] px-1 text-[10px] font-bold text-white flex items-center justify-center">
                  {unreadCount}
                </span>
              )}
            </NavLink>
          </div>
        </header>

        {/* HR Mobile Quick Switcher when on /admin/* */}
        {isHr && (
          <div className="md:hidden border-b border-[#E4E2DC] bg-white px-3 py-2 overflow-x-auto no-scrollbar">
            <div className="flex items-center gap-1.5 min-w-max">
              {adminNav.map((item) => (
                <NavLink
                  key={item.to}
                  to={item.to}
                  end={item.to === '/admin'}
                  className={({ isActive }) =>
                    `inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-medium whitespace-nowrap ${
                      isActive ? 'bg-[#111110] text-[#F5F4F0]' : 'text-[#6B6963] bg-[#F5F4F0]'
                    }`
                  }
                >
                  <item.icon className="w-3.5 h-3.5" />
                  {item.label}
                </NavLink>
              ))}
            </div>
          </div>
        )}

        <main className="flex-1 w-full max-w-5xl mx-auto px-4 py-5 pb-24 md:px-8 md:py-8 md:pb-10">
          <InstallBanner />
          <OfflineBanner />
          {children}
        </main>
      </div>

      {/* Mobile Bottom Navigation */}
      <nav className="fixed bottom-0 inset-x-0 z-40 md:hidden border-t border-[#E4E2DC] bg-white/95 backdrop-blur-sm safe-bottom">
        <div className="grid grid-cols-5 h-16">
          {employeeNav.map((item) => (
            <NavLink
              key={item.to}
              to={item.to}
              end={item.to === '/'}
              className={({ isActive }) =>
                `flex flex-col items-center justify-center gap-1 text-[11px] font-medium transition-colors ${
                  isActive ? 'text-[#111110]' : 'text-[#6B6963]'
                }`
              }
            >
              {({ isActive }) => (
                <>
                  <span
                    className={`flex items-center justify-center rounded-full px-3 py-1 transition-colors ${
                      isActive ? 'bg-[#111110] text-[#F5F4F0]' : ''
                    }`}
                  >
                    <item.icon className="w-4 h-4" />
                  </span>
                  <span>{item.label}</span>
                </>
              )}
            </NavLink>
          ))}
        </div>
      </nav>
    </div>
  );
}
