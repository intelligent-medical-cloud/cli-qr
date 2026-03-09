use std::fs;

use anyhow::Result;
use image::RgbaImage;

use crate::app::{ExportFormat, QrStyle};
use crate::qr::{finder_positions, is_finder_region};

const MODULE_PX: f64 = 20.0;
const SVG_MODULE: f64 = 10.0;
const QUIET_ZONE: f64 = 4.0;

pub struct ExportConfig {
    pub style: QrStyle,
    pub fg_data: [u8; 3],
    pub fg_finder: [u8; 3],
    pub bg: [u8; 3],
    pub transparent: bool,
    pub format: ExportFormat,
}

pub fn export(matrix: &[Vec<bool>], config: &ExportConfig, path: &str) -> Result<()> {
    match config.format {
        ExportFormat::Webp => {
            let img = render_raster(matrix, config);
            img.save_with_format(path, image::ImageFormat::WebP)?;
        }
        ExportFormat::Png => {
            let img = render_raster(matrix, config);
            img.save_with_format(path, image::ImageFormat::Png)?;
        }
        ExportFormat::Svg => {
            let svg = generate_svg(matrix, config);
            fs::write(path, svg)?;
        }
    }

    Ok(())
}

fn dark_data_modules(matrix: &[Vec<bool>]) -> impl Iterator<Item = (usize, usize)> + '_ {
    let size = matrix.len();
    matrix.iter().enumerate().flat_map(move |(y, row)| {
        row.iter()
            .enumerate()
            .filter_map(move |(x, &dark)| (dark && !is_finder_region(x, y, size)).then_some((x, y)))
    })
}

// --- SVG Generation ---

fn generate_svg(matrix: &[Vec<bool>], config: &ExportConfig) -> String {
    let size = matrix.len();
    let m = SVG_MODULE;
    let qz = QUIET_ZONE * m;
    let total = size as f64 * m + qz * 2.0;

    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {total:.0} {total:.0}" width="1024" height="1024">"#
    );

    if !config.transparent {
        let [r, g, b] = config.bg;
        svg.push_str(&format!(
            r#"<rect width="{total:.0}" height="{total:.0}" fill="rgb({r},{g},{b})"/>"#
        ));
    }

    svg_finder_patterns(&mut svg, size, m, qz, config);
    svg_data_modules(&mut svg, matrix, m, qz, config);
    svg.push_str("</svg>");

    svg
}

fn svg_finder_patterns(svg: &mut String, size: usize, m: f64, qz: f64, config: &ExportConfig) {
    let [r, g, b] = config.fg_finder;
    let fill = format!("rgb({r},{g},{b})");

    for (fx, fy) in finder_positions(size) {
        let x = fx as f64 * m + qz;
        let y = fy as f64 * m + qz;

        let outer = svg_rrect_path(x, y, 7.0 * m, 7.0 * m, m * 0.7);
        let cutout = svg_rrect_path(x + m, y + m, 5.0 * m, 5.0 * m, m * 0.5);
        svg.push_str(&format!(
            r#"<path d="{outer} {cutout}" fill="{fill}" fill-rule="evenodd"/>"#
        ));

        let dot = svg_rrect_path(x + 2.0 * m, y + 2.0 * m, 3.0 * m, 3.0 * m, m * 0.5);
        svg.push_str(&format!(r#"<path d="{dot}" fill="{fill}"/>"#));
    }
}

fn svg_data_modules(
    svg: &mut String,
    matrix: &[Vec<bool>],
    m: f64,
    qz: f64,
    config: &ExportConfig,
) {
    let [r, g, b] = config.fg_data;
    let fill = format!("rgb({r},{g},{b})");

    match config.style {
        QrStyle::Smooth => {
            let size = matrix.len();
            let pill_r = m * 0.45;
            for (y, row) in matrix.iter().enumerate() {
                let mut x = 0;
                while x < size {
                    if !row[x] || is_finder_region(x, y, size) {
                        x += 1;
                        continue;
                    }
                    let start = x;
                    while x < size && row[x] && !is_finder_region(x, y, size) {
                        x += 1;
                    }
                    let run_len = x - start;
                    let px = start as f64 * m + qz;
                    let py = y as f64 * m + qz;
                    let pw = run_len as f64 * m;
                    svg.push_str(&format!(
                        r#"<rect x="{px:.1}" y="{py:.1}" width="{pw:.1}" height="{m:.1}" rx="{pill_r:.1}" fill="{fill}"/>"#
                    ));
                }
            }
        }
        QrStyle::Square => {
            for (x, y) in dark_data_modules(matrix) {
                let px = x as f64 * m + qz;
                let py = y as f64 * m + qz;
                svg.push_str(&format!(
                    r#"<rect x="{px:.1}" y="{py:.1}" width="{m:.1}" height="{m:.1}" fill="{fill}"/>"#
                ));
            }
        }
        QrStyle::Rounded => {
            let rx = m * 0.3;
            for (x, y) in dark_data_modules(matrix) {
                let px = x as f64 * m + qz;
                let py = y as f64 * m + qz;
                svg.push_str(&format!(
                    r#"<rect x="{px:.1}" y="{py:.1}" width="{m:.1}" height="{m:.1}" rx="{rx:.1}" fill="{fill}"/>"#
                ));
            }
        }
        QrStyle::Dots => {
            let radius = m * 0.4;
            for (x, y) in dark_data_modules(matrix) {
                let cx = x as f64 * m + qz + m / 2.0;
                let cy = y as f64 * m + qz + m / 2.0;
                svg.push_str(&format!(
                    r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="{radius:.1}" fill="{fill}"/>"#
                ));
            }
        }
    }
}

fn svg_rrect_path(x: f64, y: f64, w: f64, h: f64, r: f64) -> String {
    let r = r.min(w / 2.0).min(h / 2.0);
    format!(
        "M{:.1},{:.1} H{:.1} Q{:.1},{:.1} {:.1},{:.1} V{:.1} Q{:.1},{:.1} {:.1},{:.1} H{:.1} Q{:.1},{:.1} {:.1},{:.1} V{:.1} Q{:.1},{:.1} {:.1},{:.1}Z",
        x + r,
        y,
        x + w - r,
        x + w,
        y,
        x + w,
        y + r,
        y + h - r,
        x + w,
        y + h,
        x + w - r,
        y + h,
        x + r,
        x,
        y + h,
        x,
        y + h - r,
        y + r,
        x,
        y,
        x + r,
        y,
    )
}

// --- Raster Rendering ---

fn render_raster(matrix: &[Vec<bool>], config: &ExportConfig) -> RgbaImage {
    let size = matrix.len();
    let m = MODULE_PX;
    let offset = QUIET_ZONE * m;
    let total_px = ((size as f64 + QUIET_ZONE * 2.0) * m) as u32;

    let bg_pixel = if config.transparent {
        image::Rgba([0, 0, 0, 0])
    } else {
        image::Rgba([config.bg[0], config.bg[1], config.bg[2], 255])
    };

    let mut img = RgbaImage::from_pixel(total_px, total_px, bg_pixel);
    let mut shapes: Vec<(Shape, [u8; 3])> = Vec::new();

    add_data_shapes(&mut shapes, matrix, m, offset, config);
    add_finder_shapes(&mut shapes, size, m, offset, config.fg_finder);

    for (shape, color) in &shapes {
        let (bx0, by0, bx1, by1) = shape.bounds();
        let px0 = (bx0.floor() as i64).max(0) as u32;
        let py0 = (by0.floor() as i64).max(0) as u32;
        let px1 = (bx1.ceil() as u32).min(total_px.saturating_sub(1));
        let py1 = (by1.ceil() as u32).min(total_px.saturating_sub(1));

        for py in py0..=py1 {
            for px in px0..=px1 {
                let fpx = px as f64 + 0.5;
                let fpy = py as f64 + 0.5;
                let d = shape.sdf(fpx, fpy);
                let alpha = coverage(d);
                if alpha > 0.001 {
                    blend_pixel(&mut img, px, py, *color, alpha);
                }
            }
        }
    }

    img
}

fn add_data_shapes(
    shapes: &mut Vec<(Shape, [u8; 3])>,
    matrix: &[Vec<bool>],
    m: f64,
    offset: f64,
    config: &ExportConfig,
) {
    let color = config.fg_data;

    match config.style {
        QrStyle::Smooth => {
            let size = matrix.len();
            let r = m * 0.45;
            for (y, row) in matrix.iter().enumerate() {
                let mut x = 0;
                while x < size {
                    if !row[x] || is_finder_region(x, y, size) {
                        x += 1;
                        continue;
                    }
                    let start = x;
                    while x < size && row[x] && !is_finder_region(x, y, size) {
                        x += 1;
                    }
                    let run_len = x - start;
                    shapes.push((
                        Shape::RoundedRect {
                            x: start as f64 * m + offset,
                            y: y as f64 * m + offset,
                            w: run_len as f64 * m,
                            h: m,
                            r,
                        },
                        color,
                    ));
                }
            }
        }
        QrStyle::Square => {
            for (x, y) in dark_data_modules(matrix) {
                shapes.push((
                    Shape::Rect {
                        x: x as f64 * m + offset,
                        y: y as f64 * m + offset,
                        w: m,
                        h: m,
                    },
                    color,
                ));
            }
        }
        QrStyle::Rounded => {
            let r = m * 0.3;
            for (x, y) in dark_data_modules(matrix) {
                shapes.push((
                    Shape::RoundedRect {
                        x: x as f64 * m + offset,
                        y: y as f64 * m + offset,
                        w: m,
                        h: m,
                        r,
                    },
                    color,
                ));
            }
        }
        QrStyle::Dots => {
            let r = m * 0.4;
            for (x, y) in dark_data_modules(matrix) {
                shapes.push((
                    Shape::Circle {
                        cx: x as f64 * m + offset + m / 2.0,
                        cy: y as f64 * m + offset + m / 2.0,
                        r,
                    },
                    color,
                ));
            }
        }
    }
}

fn add_finder_shapes(
    shapes: &mut Vec<(Shape, [u8; 3])>,
    size: usize,
    m: f64,
    offset: f64,
    fg: [u8; 3],
) {
    for (fx, fy) in finder_positions(size) {
        let x = fx as f64 * m + offset;
        let y = fy as f64 * m + offset;

        shapes.push((
            Shape::Ring {
                outer_x: x,
                outer_y: y,
                outer_w: 7.0 * m,
                outer_h: 7.0 * m,
                outer_r: m * 0.7,
                inner_x: x + m,
                inner_y: y + m,
                inner_w: 5.0 * m,
                inner_h: 5.0 * m,
                inner_r: m * 0.5,
            },
            fg,
        ));

        shapes.push((
            Shape::RoundedRect {
                x: x + 2.0 * m,
                y: y + 2.0 * m,
                w: 3.0 * m,
                h: 3.0 * m,
                r: m * 0.5,
            },
            fg,
        ));
    }
}

// --- SDF Shapes ---

enum Shape {
    Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    },
    RoundedRect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r: f64,
    },
    Circle {
        cx: f64,
        cy: f64,
        r: f64,
    },
    Ring {
        outer_x: f64,
        outer_y: f64,
        outer_w: f64,
        outer_h: f64,
        outer_r: f64,
        inner_x: f64,
        inner_y: f64,
        inner_w: f64,
        inner_h: f64,
        inner_r: f64,
    },
}

impl Shape {
    fn sdf(&self, px: f64, py: f64) -> f64 {
        match self {
            Shape::Rect { x, y, w, h } => sdf_rrect(px, py, *x, *y, *w, *h, 0.0),
            Shape::RoundedRect { x, y, w, h, r } => sdf_rrect(px, py, *x, *y, *w, *h, *r),
            Shape::Circle { cx, cy, r } => sdf_circle(px, py, *cx, *cy, *r),
            Shape::Ring {
                outer_x,
                outer_y,
                outer_w,
                outer_h,
                outer_r,
                inner_x,
                inner_y,
                inner_w,
                inner_h,
                inner_r,
            } => {
                let outer = sdf_rrect(px, py, *outer_x, *outer_y, *outer_w, *outer_h, *outer_r);
                let inner = sdf_rrect(px, py, *inner_x, *inner_y, *inner_w, *inner_h, *inner_r);
                outer.max(-inner)
            }
        }
    }

    fn bounds(&self) -> (f64, f64, f64, f64) {
        match self {
            Shape::Rect { x, y, w, h } | Shape::RoundedRect { x, y, w, h, .. } => {
                (x - 1.0, y - 1.0, x + w + 1.0, y + h + 1.0)
            }
            Shape::Circle { cx, cy, r } => (cx - r - 1.0, cy - r - 1.0, cx + r + 1.0, cy + r + 1.0),
            Shape::Ring {
                outer_x,
                outer_y,
                outer_w,
                outer_h,
                ..
            } => (
                outer_x - 1.0,
                outer_y - 1.0,
                outer_x + outer_w + 1.0,
                outer_y + outer_h + 1.0,
            ),
        }
    }
}

fn sdf_rrect(px: f64, py: f64, x: f64, y: f64, w: f64, h: f64, r: f64) -> f64 {
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;
    let dx = (px - cx).abs() - (w / 2.0 - r);
    let dy = (py - cy).abs() - (h / 2.0 - r);
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    let inside = dx.max(dy).min(0.0);
    outside + inside - r
}

fn sdf_circle(px: f64, py: f64, cx: f64, cy: f64, r: f64) -> f64 {
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r
}

fn coverage(d: f64) -> f64 {
    (0.5 - d).clamp(0.0, 1.0)
}

fn blend_pixel(img: &mut RgbaImage, px: u32, py: u32, color: [u8; 3], alpha: f64) {
    let dst = *img.get_pixel(px, py);
    let sa = alpha;
    let da = dst[3] as f64 / 255.0;
    let out_a = sa + da * (1.0 - sa);

    if out_a < 0.001 {
        return;
    }

    let blend = |s: u8, d: u8| -> u8 {
        ((s as f64 * sa + d as f64 * da * (1.0 - sa)) / out_a)
            .round()
            .clamp(0.0, 255.0) as u8
    };

    img.put_pixel(
        px,
        py,
        image::Rgba([
            blend(color[0], dst[0]),
            blend(color[1], dst[1]),
            blend(color[2], dst[2]),
            (out_a * 255.0).round() as u8,
        ]),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::qr;

    fn test_matrix() -> Vec<Vec<bool>> {
        qr::generate("https://example.com", crate::app::EcLevel::Medium).unwrap()
    }

    fn default_config(style: QrStyle, format: ExportFormat) -> ExportConfig {
        ExportConfig {
            style,
            fg_data: [0, 0, 0],
            fg_finder: [0, 0, 0],
            bg: [255, 255, 255],
            transparent: false,
            format,
        }
    }

    #[test]
    fn svg_generation_produces_valid_output() {
        let matrix = test_matrix();
        let config = default_config(QrStyle::Smooth, ExportFormat::Svg);
        let svg = generate_svg(&matrix, &config);

        assert!(svg.starts_with("<svg"));
        assert!(svg.ends_with("</svg>"));
        assert!(svg.contains("fill-rule=\"evenodd\""));
    }

    #[test]
    fn raster_generation_correct_dimensions() {
        let matrix = test_matrix();
        let size = matrix.len();
        let config = default_config(QrStyle::Rounded, ExportFormat::Png);
        let img = render_raster(&matrix, &config);

        let expected = ((size as f64 + QUIET_ZONE * 2.0) * MODULE_PX) as u32;
        assert_eq!(img.width(), expected);
        assert_eq!(img.height(), expected);
    }

    #[test]
    fn transparent_background_has_zero_alpha() {
        let matrix = test_matrix();
        let config = ExportConfig {
            transparent: true,
            ..default_config(QrStyle::Dots, ExportFormat::Png)
        };
        let img = render_raster(&matrix, &config);
        let corner = img.get_pixel(0, 0);
        assert_eq!(corner[3], 0);
    }

    #[test]
    fn all_styles_generate_svg() {
        let matrix = test_matrix();
        for style in QrStyle::ALL {
            let config = default_config(style, ExportFormat::Svg);
            let svg = generate_svg(&matrix, &config);
            assert!(svg.contains("<svg"), "Style {:?} failed SVG gen", style);
        }
    }

    #[test]
    fn all_styles_generate_raster() {
        let matrix = test_matrix();
        for style in QrStyle::ALL {
            let config = default_config(style, ExportFormat::Png);
            let img = render_raster(&matrix, &config);
            assert!(img.width() > 0, "Style {:?} produced empty image", style);
        }
    }

    #[test]
    fn export_svg_to_file() {
        let matrix = test_matrix();
        let config = default_config(QrStyle::Smooth, ExportFormat::Svg);
        let path = "/tmp/cli_qr_test.svg";
        export(&matrix, &config, path).unwrap();
        let content = std::fs::read_to_string(path).unwrap();
        assert!(content.starts_with("<svg"));
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn export_png_to_file() {
        let matrix = test_matrix();
        let config = default_config(QrStyle::Rounded, ExportFormat::Png);
        let path = "/tmp/cli_qr_test.png";
        export(&matrix, &config, path).unwrap();
        assert!(std::fs::metadata(path).unwrap().len() > 0);
        std::fs::remove_file(path).ok();
    }
}
