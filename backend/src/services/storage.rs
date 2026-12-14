use crate::error::{AppError, AppResult};
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub fn save_bytes(
    base_upload_dir: &Path,
    category: &str,
    extension: &str,
    bytes: &[u8],
) -> AppResult<String> {
    if category != "selfies" && category != "attachments" {
        return Err(AppError::bad_request("Kategori file tidak valid"));
    }
    let dir = base_upload_dir.join(category);
    std::fs::create_dir_all(&dir)
        .map_err(|e| AppError::internal(format!("Gagal membuat folder upload: {e}")))?;

    let filename = format!("{}.{}", Uuid::new_v4(), extension);
    let target = dir.join(&filename);
    std::fs::write(&target, bytes)
        .map_err(|e| AppError::internal(format!("Gagal menyimpan file: {e}")))?;

    Ok(format!("{category}/{filename}"))
}

pub fn resolve_safe_path(base_upload_dir: &Path, category: &str, filename: &str) -> AppResult<PathBuf> {
    if category != "selfies" && category != "attachments" {
        return Err(AppError::bad_request("Kategori file tidak valid"));
    }
    if filename.is_empty()
        || filename.contains("..")
        || filename.contains('/')
        || filename.contains('\\')
    {
        return Err(AppError::bad_request("Nama file tidak valid"));
    }
    Ok(base_upload_dir.join(category).join(filename))
}
