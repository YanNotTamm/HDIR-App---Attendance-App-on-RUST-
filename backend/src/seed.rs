use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHasher};
use chrono::Datelike;
use sqlx::SqlitePool;

pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| format!("Failed to hash password: {e}"))
}

pub async fn run_seed(pool: &SqlitePool) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Roles
    for role in ["admin", "hr", "employee"] {
        sqlx::query("INSERT OR IGNORE INTO roles (name) VALUES (?)")
            .bind(role)
            .execute(pool)
            .await?;
    }

    // Departments
    for (name, desc) in [
        ("Engineering", "Tim Pengembangan Perangkat Lunak & Infrastruktur"),
        ("Human Resources", "Tim Manajemen SDM & Operasional HR"),
        ("Operations", "Tim Operasional Kantor & Lapangan"),
    ] {
        sqlx::query("INSERT OR IGNORE INTO departments (name, description) VALUES (?, ?)")
            .bind(name)
            .bind(desc)
            .execute(pool)
            .await?;
    }

    // Shifts
    sqlx::query(
        "INSERT OR IGNORE INTO shifts (name, start_time, end_time, grace_minutes, work_days, timezone, is_default)
         VALUES ('Reguler WIB (08:00-17:00)', '08:00', '17:00', 15, '1,2,3,4,5', 'Asia/Jakarta', 1)",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "INSERT OR IGNORE INTO shifts (name, start_time, end_time, grace_minutes, work_days, timezone, is_default)
         VALUES ('Shift Siang (13:00-22:00)', '13:00', '22:00', 15, '1,2,3,4,5,6', 'Asia/Jakarta', 0)",
    )
    .execute(pool)
    .await?;

    let default_shift_id: i64 = sqlx::query_scalar("SELECT id FROM shifts WHERE is_default = 1 LIMIT 1")
        .fetch_one(pool)
        .await?;

    // Offices (only insert if empty)
    let office_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM offices")
        .fetch_one(pool)
        .await?;
    if office_count == 0 {
        sqlx::query(
            "INSERT INTO offices (name, latitude, longitude, radius_meters, address, default_shift_id)
             VALUES ('Kantor Pusat Jakarta', -6.2088, 106.8456, 150, 'Jl. Jend. Sudirman Kav. 52-53, Jakarta Selatan', ?)",
        )
        .bind(default_shift_id)
        .execute(pool)
        .await?;
    }

    let office_id: i64 = sqlx::query_scalar("SELECT id FROM offices ORDER BY id ASC LIMIT 1")
        .fetch_one(pool)
        .await?;

    // Leave types
    for (name, quota, carry, req_att) in [
        ("Cuti Tahunan", 12.0, 1, 0),
        ("Cuti Sakit", 12.0, 0, 1),
        ("Cuti Khusus", 3.0, 0, 0),
    ] {
        sqlx::query(
            "INSERT OR IGNORE INTO leave_types (name, default_annual_quota, carry_over_allowed, requires_attachment)
             VALUES (?, ?, ?, ?)",
        )
        .bind(name)
        .bind(quota)
        .bind(carry)
        .bind(req_att)
        .execute(pool)
        .await?;
    }

    // Holidays (sample national holidays for current year)
    let year = chrono::Utc::now().year();
    for (month_day, name) in [
        ("01-01", "Tahun Baru Masehi"),
        ("08-17", "Hari Kemerdekaan RI"),
        ("12-25", "Hari Raya Natal"),
    ] {
        let date_str = format!("{year}-{month_day}");
        sqlx::query("INSERT OR IGNORE INTO holidays (date, name, is_national) VALUES (?, ?, 1)")
            .bind(date_str)
            .bind(name)
            .execute(pool)
            .await?;
    }

    // Default App Settings
    for (key, val) in [
        ("enforce_device_binding", "false"),
        ("face_match_threshold", "0.45"),
        ("require_liveness", "false"),
        ("require_face_on_checkin", "true"),
    ] {
        sqlx::query("INSERT OR IGNORE INTO app_settings (key, value) VALUES (?, ?)")
            .bind(key)
            .bind(val)
            .execute(pool)
            .await?;
    }

    // Demo Users (only seed if users table is empty)
    let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;

    if user_count == 0 {
        let admin_role: i64 = sqlx::query_scalar("SELECT id FROM roles WHERE name = 'admin'")
            .fetch_one(pool)
            .await?;
        let hr_role: i64 = sqlx::query_scalar("SELECT id FROM roles WHERE name = 'hr'")
            .fetch_one(pool)
            .await?;
        let emp_role: i64 = sqlx::query_scalar("SELECT id FROM roles WHERE name = 'employee'")
            .fetch_one(pool)
            .await?;

        let eng_dept: i64 = sqlx::query_scalar("SELECT id FROM departments WHERE name = 'Engineering'")
            .fetch_one(pool)
            .await?;
        let hr_dept: i64 = sqlx::query_scalar("SELECT id FROM departments WHERE name = 'Human Resources'")
            .fetch_one(pool)
            .await?;

        let demo_users = [
            ("Administrator HDIR", "admin@hdir.local", "Admin123!", "ADM-001", admin_role, hr_dept),
            ("Sari HR Manager", "hr@hdir.local", "Hr123456!", "HR-001", hr_role, hr_dept),
            ("Budi Santoso", "employee@hdir.local", "Employee123!", "EMP-001", emp_role, eng_dept),
        ];

        for (name, email, pass, code, role_id, dept_id) in demo_users {
            let hash = hash_password(pass)?;
            let res = sqlx::query(
                "INSERT INTO users (name, email, password_hash, employee_code, phone, status, role_id, department_id, office_id, shift_id)
                 VALUES (?, ?, ?, ?, '081234567890', 'active', ?, ?, ?, ?)",
            )
            .bind(name)
            .bind(email)
            .bind(hash)
            .bind(code)
            .bind(role_id)
            .bind(dept_id)
            .bind(office_id)
            .bind(default_shift_id)
            .execute(pool)
            .await?;

            let uid = res.last_insert_rowid();
            let leave_types: Vec<(i64, f64)> =
                sqlx::query_as("SELECT id, default_annual_quota FROM leave_types")
                    .fetch_all(pool)
                    .await?;
            for (lt_id, quota) in leave_types {
                sqlx::query(
                    "INSERT OR IGNORE INTO leave_quotas (user_id, leave_type_id, year, quota_days, used_days)
                     VALUES (?, ?, ?, ?, 0.0)",
                )
                .bind(uid)
                .bind(lt_id)
                .bind(year)
                .bind(quota)
                .execute(pool)
                .await?;
            }
        }
    }

    Ok(())
}
