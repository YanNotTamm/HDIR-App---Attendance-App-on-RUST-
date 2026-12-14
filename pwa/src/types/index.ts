export type Role = 'admin' | 'hr' | 'employee';

export interface UserProfile {
  id: number;
  name: string;
  email: string;
  employee_code: string;
  phone: string | null;
  avatar_url: string | null;
  join_date: string;
  status: 'active' | 'inactive';
  role: Role;
  department_id: number | null;
  department_name: string | null;
  office_id: number | null;
  office_name: string | null;
  office_latitude: number | null;
  office_longitude: number | null;
  office_radius_meters: number | null;
  shift_id: number | null;
  shift_name: string | null;
  shift_start_time: string | null;
  shift_end_time: string | null;
  shift_grace_minutes: number | null;
  shift_timezone: string | null;
  face_enrolled: boolean;
}

export interface AttendanceRecord {
  id: number;
  user_id: number;
  user_name: string;
  employee_code: string;
  check_type: 'in' | 'out';
  timestamp: string;
  local_date: string;
  latitude: number;
  longitude: number;
  distance_meters: number | null;
  mode: 'normal' | 'remote';
  photo_url: string | null;
  face_match_score: number | null;
  liveness_score: number | null;
  device_uid: string | null;
  status: 'approved' | 'pending' | 'rejected';
  reason: string | null;
  late_minutes: number;
  early_leave_minutes: number;
  approved_by: number | null;
  approved_at: string | null;
  offline_synced: number;
}

export interface TodayAttendance {
  local_date: string;
  checked_in: boolean;
  checked_out: boolean;
  check_in: AttendanceRecord | null;
  check_out: AttendanceRecord | null;
  records: AttendanceRecord[];
}

export interface Office {
  id: number;
  name: string;
  latitude: number;
  longitude: number;
  radius_meters: number;
  address: string | null;
  default_shift_id: number | null;
}

export interface Department {
  id: number;
  name: string;
  description: string | null;
  created_at: string;
}

export interface Shift {
  id: number;
  name: string;
  start_time: string;
  end_time: string;
  grace_minutes: number;
  work_days: string;
  timezone: string;
  is_default: number;
}

export interface Holiday {
  id: number;
  date: string;
  name: string;
  is_national: number;
}

export interface LeaveType {
  id: number;
  name: string;
  default_annual_quota: number;
  carry_over_allowed: number;
  requires_attachment: number;
}

export interface LeaveQuota {
  id: number;
  user_id: number;
  leave_type_id: number;
  leave_type_name: string;
  year: number;
  quota_days: number;
  used_days: number;
  remaining_days: number;
}

export interface LeaveRequest {
  id: number;
  user_id: number;
  user_name: string;
  employee_code: string;
  leave_type_id: number;
  leave_type_name: string;
  start_date: string;
  end_date: string;
  day_type: 'full' | 'half_morning' | 'half_afternoon';
  total_days: number;
  reason: string;
  attachment_url: string | null;
  status: 'pending' | 'approved' | 'rejected' | 'cancelled';
  approved_at: string | null;
  review_note: string | null;
  created_at: string;
}

export interface OvertimeRequest {
  id: number;
  user_id: number;
  user_name: string;
  employee_code: string;
  work_date: string;
  start_time: string;
  end_time: string;
  duration_minutes: number;
  reason: string;
  status: 'pending' | 'approved' | 'rejected';
  review_note: string | null;
  created_at: string;
}

export interface CorrectionRequest {
  id: number;
  user_id: number;
  user_name: string;
  employee_code: string;
  attendance_id: number | null;
  target_date: string;
  check_type: 'in' | 'out';
  requested_timestamp: string;
  reason: string;
  status: 'pending' | 'approved' | 'rejected';
  review_note: string | null;
  created_at: string;
}

export interface NotificationItem {
  id: number;
  user_id: number;
  title: string;
  body: string;
  type: 'info' | 'approval' | 'alert';
  is_read: number;
  created_at: string;
}

export interface DeviceItem {
  id: number;
  user_id: number;
  device_uid: string;
  device_name: string | null;
  platform: string | null;
  is_active: number;
  last_seen_at: string;
}

export interface ReportRow {
  date: string;
  user_id: number;
  employee_code: string;
  user_name: string;
  department_name: string | null;
  check_in: string | null;
  check_out: string | null;
  mode: string;
  status: string;
  work_minutes: number;
  late_minutes: number;
  early_leave_minutes: number;
  approved_overtime_minutes: number;
}

export interface AuditLogItem {
  id: number;
  actor_id: number;
  actor_name: string | null;
  action: string;
  entity: string;
  entity_id: number;
  meta: string | null;
  created_at: string;
}

export interface AppSetting {
  key: string;
  value: string;
  updated_at: string;
}

export interface TodaySummary {
  date: string;
  total_active_employees: number;
  present_today: number;
  late_today: number;
  remote_today: number;
  pending_approvals: {
    remote_attendance: number;
    leaves: number;
    overtime: number;
    corrections: number;
    total: number;
  };
}
