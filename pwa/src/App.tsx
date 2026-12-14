import React from 'react';
import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom';
import { AuthProvider, useAuth } from './context/AuthContext';
import { RealtimeProvider } from './context/RealtimeContext';
import { Layout } from './components/Layout';
import { LoginPage } from './pages/LoginPage';
import { HomePage } from './pages/HomePage';
import { AttendancePage } from './pages/AttendancePage';
import { HistoryPage } from './pages/HistoryPage';
import { RequestsPage } from './pages/RequestsPage';
import { NotificationsPage } from './pages/NotificationsPage';
import { ProfilePage } from './pages/ProfilePage';
import { AdminDashboardPage } from './pages/admin/AdminDashboardPage';
import { ApprovalsPage } from './pages/admin/ApprovalsPage';
import { EmployeesPage } from './pages/admin/EmployeesPage';
import { OrganizationPage } from './pages/admin/OrganizationPage';
import { ReportsPage } from './pages/admin/ReportsPage';
import { AuditSettingsPage } from './pages/admin/AuditSettingsPage';

function Protected({
  children,
  roles,
}: {
  children: React.ReactNode;
  roles?: Array<'admin' | 'hr' | 'employee'>;
}) {
  const { user, loading } = useAuth();
  if (loading) {
    return (
      <div className="min-h-screen bg-[#F5F4F0] flex items-center justify-center text-xs font-mono-num uppercase tracking-widest text-[#6B6963]">
        Memuat sesi...
      </div>
    );
  }
  if (!user) return <Navigate to="/login" replace />;
  if (roles && !roles.includes(user.role)) return <Navigate to="/" replace />;
  return <Layout>{children}</Layout>;
}

export function App() {
  return (
    <AuthProvider>
      <RealtimeProvider>
        <BrowserRouter>
          <Routes>
            <Route path="/login" element={<LoginPage />} />
            <Route path="/" element={<Protected><HomePage /></Protected>} />
            <Route path="/attendance" element={<Protected><AttendancePage /></Protected>} />
            <Route path="/history" element={<Protected><HistoryPage /></Protected>} />
            <Route path="/requests" element={<Protected><RequestsPage /></Protected>} />
            <Route path="/notifications" element={<Protected><NotificationsPage /></Protected>} />
            <Route path="/profile" element={<Protected><ProfilePage /></Protected>} />

            <Route path="/admin" element={<Protected roles={['admin', 'hr']}><AdminDashboardPage /></Protected>} />
            <Route path="/admin/approvals" element={<Protected roles={['admin', 'hr']}><ApprovalsPage /></Protected>} />
            <Route path="/admin/employees" element={<Protected roles={['admin', 'hr']}><EmployeesPage /></Protected>} />
            <Route path="/admin/organization" element={<Protected roles={['admin', 'hr']}><OrganizationPage /></Protected>} />
            <Route path="/admin/reports" element={<Protected roles={['admin', 'hr']}><ReportsPage /></Protected>} />
            <Route path="/admin/settings" element={<Protected roles={['admin', 'hr']}><AuditSettingsPage /></Protected>} />

            <Route path="*" element={<Navigate to="/" replace />} />
          </Routes>
        </BrowserRouter>
      </RealtimeProvider>
    </AuthProvider>
  );
}

export default App;
