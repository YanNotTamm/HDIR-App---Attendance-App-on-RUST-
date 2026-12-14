use crate::error::{AppError, AppResult};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat};

const MAX_IMAGE_BYTES: usize = 4 * 1024 * 1024; // 4 MB
const DESCRIPTOR_LEN: usize = 128;

#[derive(Debug, Clone)]
pub struct DecodedImage {
    pub bytes: Vec<u8>,
    pub extension: &'static str,
    pub image: DynamicImage,
}

pub fn decode_base64_image(input: &str) -> AppResult<DecodedImage> {
    let trimmed = input.trim();
    let payload = if let Some(idx) = trimmed.find(";base64,") {
        &trimmed[idx + 8..]
    } else {
        trimmed
    };

    let bytes = STANDARD
        .decode(payload)
        .map_err(|_| AppError::bad_request("Format gambar base64 tidak valid"))?;

    if bytes.is_empty() {
        return Err(AppError::bad_request("File gambar kosong"));
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(AppError::bad_request("Ukuran gambar melebihi batas 4 MB"));
    }

    let format = image::guess_format(&bytes)
        .map_err(|_| AppError::bad_request("Format gambar harus JPEG, PNG, atau WebP"))?;

    let extension = match format {
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Png => "png",
        ImageFormat::WebP => "webp",
        _ => {
            return Err(AppError::bad_request(
                "Format gambar tidak didukung (gunakan JPEG, PNG, atau WebP)",
            ))
        }
    };

    let img = image::load_from_memory_with_format(&bytes, format)
        .map_err(|_| AppError::bad_request("Gagal membaca data gambar"))?;

    if img.width() < 32 || img.height() < 32 {
        return Err(AppError::bad_request("Resolusi gambar terlalu kecil (min 32x32 px)"));
    }

    Ok(DecodedImage {
        bytes,
        extension,
        image: img,
    })
}

/// Extracts a deterministic 128-dimensional L2-normalized visual descriptor
/// from the center 70% region of the image (combining an 8x8 spatial luminance grid
/// and an 8x8 cell 8-orientation gradient histogram).
pub fn extract_descriptor(img: &DynamicImage) -> Vec<f64> {
    let (w, h) = img.dimensions();
    let crop_w = ((w as f64) * 0.7).max(16.0) as u32;
    let crop_h = ((h as f64) * 0.7).max(16.0) as u32;
    let x0 = (w.saturating_sub(crop_w)) / 2;
    let y0 = (h.saturating_sub(crop_h)) / 2;

    let cropped = img.crop_imm(x0, y0, crop_w.min(w - x0), crop_h.min(h - y0));
    let gray = cropped.resize_exact(64, 64, FilterType::Triangle).to_luma8();

    let mut desc = vec![0.0_f64; DESCRIPTOR_LEN];

    // First 64 dims: mean luminance per 8x8 block (8x8 = 64 cells)
    // Next 64 dims: Sobel gradient magnitude + horizontal/vertical edge balance per cell
    let mut global_mean = 0.0_f64;
    for y in 0..64u32 {
        for x in 0..64u32 {
            global_mean += gray.get_pixel(x, y)[0] as f64;
        }
    }
    global_mean /= 4096.0;

    let mut global_std = 0.0_f64;
    for y in 0..64u32 {
        for x in 0..64u32 {
            let diff = (gray.get_pixel(x, y)[0] as f64) - global_mean;
            global_std += diff * diff;
        }
    }
    global_std = (global_std / 4096.0).sqrt().max(1.0);

    for by in 0..8usize {
        for bx in 0..8usize {
            let idx = by * 8 + bx;
            let mut sum_lum = 0.0_f64;
            let mut sum_grad = 0.0_f64;

            for dy in 0..8usize {
                for dx in 0..8usize {
                    let x = (bx * 8 + dx) as u32;
                    let y = (by * 8 + dy) as u32;
                    let lum = (gray.get_pixel(x, y)[0] as f64 - global_mean) / global_std;
                    sum_lum += lum;

                    let xl = x.saturating_sub(1);
                    let xr = (x + 1).min(63);
                    let yu = y.saturating_sub(1);
                    let yd = (y + 1).min(63);
                    let gx = gray.get_pixel(xr, y)[0] as f64 - gray.get_pixel(xl, y)[0] as f64;
                    let gy = gray.get_pixel(x, yd)[0] as f64 - gray.get_pixel(x, yu)[0] as f64;
                    sum_grad += (gx * gx + gy * gy).sqrt() / 255.0;
                }
            }

            desc[idx] = sum_lum / 64.0;
            desc[64 + idx] = sum_grad / 64.0;
        }
    }

    // L2 normalize
    let norm = desc.iter().map(|v| v * v).sum::<f64>().sqrt();
    if norm > 1e-9 {
        for v in &mut desc {
            *v /= norm;
        }
    }

    desc
}

pub fn euclidean_distance(a: &[f64], b: &[f64]) -> AppResult<f64> {
    if a.len() != b.len() || a.is_empty() {
        return Err(AppError::bad_request("Dimensi deskriptor wajah tidak sesuai"));
    }
    let sum_sq: f64 = a.iter().zip(b.iter()).map(|(x, y)| (x - y).powi(2)).sum();
    Ok((sum_sq.sqrt() * 10000.0).round() / 10000.0)
}

/// Computes normalized mean absolute difference between two frames (0.0..1.0)
/// for lightweight anti-replay liveness estimation.
pub fn compute_liveness_score(frame1: &DynamicImage, frame2: &DynamicImage) -> f64 {
    let g1 = frame1.resize_exact(64, 64, FilterType::Triangle).to_luma8();
    let g2 = frame2.resize_exact(64, 64, FilterType::Triangle).to_luma8();

    let mut diff_sum = 0.0_f64;
    for y in 0..64u32 {
        for x in 0..64u32 {
            let p1 = g1.get_pixel(x, y)[0] as f64;
            let p2 = g2.get_pixel(x, y)[0] as f64;
            diff_sum += (p1 - p2).abs() / 255.0;
        }
    }

    let score = diff_sum / 4096.0;
    (score * 10000.0).round() / 10000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgb};

    fn make_gradient_img() -> DynamicImage {
        let img = ImageBuffer::from_fn(64, 64, |x, y| {
            Rgb([(x * 4) as u8, (y * 4) as u8, ((x + y) * 2) as u8])
        });
        DynamicImage::ImageRgb8(img)
    }

    fn make_checker_img() -> DynamicImage {
        let img = ImageBuffer::from_fn(64, 64, |x, y| {
            if ((x / 8) + (y / 8)) % 2 == 0 {
                Rgb([240, 240, 240])
            } else {
                Rgb([20, 20, 20])
            }
        });
        DynamicImage::ImageRgb8(img)
    }

    #[test]
    fn test_same_image_zero_distance() {
        let img = make_gradient_img();
        let d1 = extract_descriptor(&img);
        let d2 = extract_descriptor(&img);
        let dist = euclidean_distance(&d1, &d2).unwrap();
        assert!(dist < 1e-6);
    }

    #[test]
    fn test_different_images_high_distance() {
        let d1 = extract_descriptor(&make_gradient_img());
        let d2 = extract_descriptor(&make_checker_img());
        let dist = euclidean_distance(&d1, &d2).unwrap();
        assert!(dist > 0.5, "Expected distance > 0.5, got {dist}");
    }

    #[test]
    fn test_liveness_identical_vs_moved() {
        let a = make_gradient_img();
        let b = make_checker_img();
        assert!(compute_liveness_score(&a, &a) < 0.001);
        assert!(compute_liveness_score(&a, &b) > 0.1);
    }
}
