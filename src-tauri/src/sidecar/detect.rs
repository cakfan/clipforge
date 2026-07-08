use crate::state::clip::FaceRegion;
use image::GenericImageView;

fn detect_faces_hsv(img: &image::DynamicImage) -> Vec<FaceRegion> {
    let (w, h) = img.dimensions();
    let rgb = img.to_rgb8();

    let mut skin_pixels_x = Vec::new();
    let mut skin_pixels_y = Vec::new();

    for y in 0..h {
        for x in 0..w {
            let pixel = rgb.get_pixel(x, y);
            let r = pixel[0] as f32 / 255.0;
            let g = pixel[1] as f32 / 255.0;
            let b = pixel[2] as f32 / 255.0;

            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            let delta = max_c - min_c;

            let mut h_val = 0.0;
            if delta > 0.0 {
                if max_c == r {
                    h_val = 60.0 * (((g - b) / delta) % 6.0);
                } else if max_c == g {
                    h_val = 60.0 * (((b - r) / delta) + 2.0);
                } else {
                    h_val = 60.0 * (((r - g) / delta) + 4.0);
                }
            }
            if h_val < 0.0 {
                h_val += 360.0;
            }

            let s = if max_c > 0.0 { delta / max_c } else { 0.0 };
            let v = max_c;

            let is_skin = h_val >= 0.0 && h_val <= 50.0 && s >= 0.2 && s <= 0.68 && v >= 0.35 && v <= 1.0;

            if is_skin {
                skin_pixels_x.push(x);
                skin_pixels_y.push(y);
            }
        }
    }

    if skin_pixels_x.len() < 100 {
        return Vec::new();
    }

    let sum_x: u32 = skin_pixels_x.iter().sum();
    let sum_y: u32 = skin_pixels_y.iter().sum();
    let count = skin_pixels_x.len() as u32;

    let cx = sum_x as f64 / count as f64;
    let cy = sum_y as f64 / count as f64;

    let min_x = *skin_pixels_x.iter().min().unwrap_or(&0) as f64;
    let max_x = *skin_pixels_x.iter().max().unwrap_or(&0) as f64;
    let min_y = *skin_pixels_y.iter().min().unwrap_or(&0) as f64;
    let max_y = *skin_pixels_y.iter().max().unwrap_or(&0) as f64;

    vec![FaceRegion {
        x_center: cx / w as f64,
        y_center: cy / h as f64,
        width: (max_x - min_x) / w as f64,
        height: (max_y - min_y) / h as f64,
        confidence: count as f64 / (w * h) as f64,
    }]
}

pub fn detect_faces_in_frame(frame_path: &str) -> Result<Vec<FaceRegion>, String> {
    let img = image::open(frame_path).map_err(|e| format!("Failed to open frame: {}", e))?;

    let regions = detect_faces_hsv(&img);

    if regions.is_empty() {
        return Ok(Vec::new());
    }

    Ok(regions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_crop_empty_regions() {
        let (x, y, w, h) = super::compute_crop_region(&[], 1920, 1080);
        let expected_w = (1080.0 * 9.0 / 16.0) as u32;
        assert_eq!(y, 0);
        assert_eq!(h, 1080);
        assert_eq!(w, expected_w);
        assert_eq!(x, (1920 - expected_w) / 2);
    }

    #[test]
    fn test_compute_crop_with_faces() {
        let regions = vec![FaceRegion {
            x_center: 0.5,
            y_center: 0.5,
            width: 0.3,
            height: 0.4,
            confidence: 0.9,
        }];
        let (_x, y, w, h) = super::compute_crop_region(&regions, 1920, 1080);
        assert_eq!(y, 0);
        assert_eq!(h, 1080);
        assert!(w > 0);
    }
}

pub fn compute_crop_region(
    regions: &[FaceRegion],
    frame_width: u32,
    frame_height: u32,
) -> (u32, u32, u32, u32) {
    let target_ratio = 9.0 / 16.0;

    if regions.is_empty() {
        let crop_w = (frame_height as f64 * target_ratio) as u32;
        let x = (frame_width - crop_w) / 2;
        return (x, 0, crop_w, frame_height);
    }

    let avg_x: f64 = regions.iter().map(|r| r.x_center).sum::<f64>() / regions.len() as f64;

    let crop_h = frame_height;
    let crop_w = (crop_h as f64 * target_ratio) as u32;

    let desired_center_x = avg_x * frame_width as f64;
    let mut x = (desired_center_x - crop_w as f64 / 2.0) as i32;
    x = x.max(0).min((frame_width - crop_w) as i32);

    (x as u32, 0, crop_w, crop_h)
}
