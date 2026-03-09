use crate::app::EcLevel;

pub fn generate(data: &str, ec_level: EcLevel) -> Option<Vec<Vec<bool>>> {
    let code = qrcode::QrCode::with_error_correction_level(
        data.as_bytes(),
        ec_level.to_qrcode_ec(),
    )
    .ok()?;

    let width = code.width();
    let colors = code.to_colors();

    Some(
        (0..width)
            .map(|y| {
                (0..width)
                    .map(|x| colors[y * width + x] == qrcode::Color::Dark)
                    .collect()
            })
            .collect(),
    )
}

pub fn is_finder_region(x: usize, y: usize, size: usize) -> bool {
    (y < 7 && (x < 7 || x >= size - 7)) || (x < 7 && y >= size - 7)
}

pub fn finder_positions(size: usize) -> [(usize, usize); 3] {
    [(0, 0), (size - 7, 0), (0, size - 7)]
}
