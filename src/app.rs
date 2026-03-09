use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::export;
use crate::qr;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Input,
    Preview,
    Export,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QrStyle {
    Square,
    Smooth,
    Rounded,
    Dots,
}

impl QrStyle {
    pub const ALL: [Self; 4] = [Self::Square, Self::Smooth, Self::Rounded, Self::Dots];

    pub fn name(self) -> &'static str {
        match self {
            Self::Square => "Square",
            Self::Smooth => "Smooth",
            Self::Rounded => "Rounded",
            Self::Dots => "Dots",
        }
    }

    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|&s| s == self).unwrap();
        Self::ALL[(i + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let i = Self::ALL.iter().position(|&s| s == self).unwrap();
        Self::ALL[(i + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EcLevel {
    Low,
    Medium,
    Quartile,
    High,
}

impl EcLevel {
    pub const ALL: [Self; 4] = [Self::Low, Self::Medium, Self::Quartile, Self::High];

    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::Quartile => "Quartile",
            Self::High => "High",
        }
    }

    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|&s| s == self).unwrap();
        Self::ALL[(i + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let i = Self::ALL.iter().position(|&s| s == self).unwrap();
        Self::ALL[(i + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn to_qrcode_ec(self) -> qrcode::EcLevel {
        match self {
            Self::Low => qrcode::EcLevel::L,
            Self::Medium => qrcode::EcLevel::M,
            Self::Quartile => qrcode::EcLevel::Q,
            Self::High => qrcode::EcLevel::H,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Webp,
    Png,
    Svg,
}

impl ExportFormat {
    pub const ALL: [Self; 3] = [Self::Webp, Self::Png, Self::Svg];

    pub fn name(self) -> &'static str {
        match self {
            Self::Webp => "WebP",
            Self::Png => "PNG",
            Self::Svg => "SVG",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Webp => "webp",
            Self::Png => "png",
            Self::Svg => "svg",
        }
    }

    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|&s| s == self).unwrap();
        Self::ALL[(i + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let i = Self::ALL.iter().position(|&s| s == self).unwrap();
        Self::ALL[(i + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Style,
    EcLevel,
    FgData,
    FgFinder,
    BgColor,
    BgTransparent,
    Format,
}

impl Setting {
    pub const ALL: [Self; 7] = [
        Self::Style,
        Self::EcLevel,
        Self::FgData,
        Self::FgFinder,
        Self::BgColor,
        Self::BgTransparent,
        Self::Format,
    ];
}

pub struct App {
    pub screen: Screen,
    pub input: String,
    pub cursor_pos: usize,
    pub qr_matrix: Option<Vec<Vec<bool>>>,
    pub style: QrStyle,
    pub ec_level: EcLevel,
    pub fg_data: [u8; 3],
    pub fg_finder: [u8; 3],
    pub bg: [u8; 3],
    pub bg_transparent: bool,
    pub format: ExportFormat,
    pub active_setting: usize,
    pub input_focused: bool,
    pub color_edit_buf: String,
    pub editing_color: bool,
    pub export_path: String,
    pub message: Option<(String, bool)>,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Input,
            input: String::new(),
            cursor_pos: 0,
            qr_matrix: None,
            style: QrStyle::Smooth,
            ec_level: EcLevel::Medium,
            fg_data: [0, 0, 0],
            fg_finder: [0, 0, 0],
            bg: [255, 255, 255],
            bg_transparent: false,
            format: ExportFormat::Webp,
            active_setting: 0,
            input_focused: false,
            color_edit_buf: String::new(),
            editing_color: false,
            export_path: String::new(),
            message: None,
            should_quit: false,
        }
    }

    pub fn active_setting(&self) -> Setting {
        Setting::ALL[self.active_setting]
    }

    fn generate_qr(&mut self) {
        if self.input.is_empty() {
            return;
        }
        self.qr_matrix = qr::generate(&self.input, self.ec_level);
        if self.qr_matrix.is_some() {
            self.screen = Screen::Preview;
            self.message = None;
        } else {
            self.message = Some(("Failed to generate QR code".into(), true));
        }
    }

    fn default_export_path(&self) -> String {
        format!("qr_output.{}", self.format.extension())
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.should_quit = true;
            return;
        }

        match self.screen {
            Screen::Input => self.handle_input_key(key),
            Screen::Preview => self.handle_preview_key(key),
            Screen::Export => self.handle_export_key(key),
        }
    }

    fn handle_input_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.should_quit = true,
            KeyCode::Enter => self.generate_qr(),
            KeyCode::Char(c) => {
                self.input.insert(self.cursor_pos, c);
                self.cursor_pos += 1;
            }
            KeyCode::Backspace => {
                if self.cursor_pos > 0 {
                    self.cursor_pos -= 1;
                    self.input.remove(self.cursor_pos);
                }
            }
            KeyCode::Delete => {
                if self.cursor_pos < self.input.len() {
                    self.input.remove(self.cursor_pos);
                }
            }
            KeyCode::Left => self.cursor_pos = self.cursor_pos.saturating_sub(1),
            KeyCode::Right => self.cursor_pos = (self.cursor_pos + 1).min(self.input.len()),
            KeyCode::Home => self.cursor_pos = 0,
            KeyCode::End => self.cursor_pos = self.input.len(),
            _ => {}
        }
    }

    fn handle_preview_key(&mut self, key: KeyEvent) {
        if self.editing_color {
            self.handle_color_edit_key(key);
            return;
        }

        if self.message.is_some() {
            self.message = None;
            return;
        }

        if self.input_focused {
            self.handle_preview_input_key(key);
            return;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Char('e') => {
                if self.qr_matrix.is_some() {
                    self.export_path = self.default_export_path();
                    self.screen = Screen::Export;
                }
            }
            KeyCode::Tab | KeyCode::BackTab => self.input_focused = true,
            KeyCode::Down => {
                self.active_setting = (self.active_setting + 1).min(Setting::ALL.len() - 1);
            }
            KeyCode::Up => {
                self.active_setting = self.active_setting.saturating_sub(1);
            }
            KeyCode::Left => self.change_setting_prev(),
            KeyCode::Right => self.change_setting_next(),
            KeyCode::Enter | KeyCode::Char(' ') => self.activate_setting(),
            _ => {}
        }
    }

    fn handle_preview_input_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.should_quit = true,
            KeyCode::Tab | KeyCode::BackTab => self.input_focused = false,
            KeyCode::Enter => {
                self.input_focused = false;
                self.active_setting = 0;
            }
            KeyCode::Char(c) => {
                self.input.insert(self.cursor_pos, c);
                self.cursor_pos += 1;
                self.regenerate_qr();
            }
            KeyCode::Backspace => {
                if self.cursor_pos > 0 {
                    self.cursor_pos -= 1;
                    self.input.remove(self.cursor_pos);
                    self.regenerate_qr();
                }
            }
            KeyCode::Delete => {
                if self.cursor_pos < self.input.len() {
                    self.input.remove(self.cursor_pos);
                    self.regenerate_qr();
                }
            }
            KeyCode::Left => self.cursor_pos = self.cursor_pos.saturating_sub(1),
            KeyCode::Right => self.cursor_pos = (self.cursor_pos + 1).min(self.input.len()),
            KeyCode::Home => self.cursor_pos = 0,
            KeyCode::End => self.cursor_pos = self.input.len(),
            _ => {}
        }
    }

    fn change_setting_prev(&mut self) {
        match self.active_setting() {
            Setting::Style => self.style = self.style.prev(),
            Setting::EcLevel => {
                self.ec_level = self.ec_level.prev();
                self.regenerate_qr();
            }
            Setting::FgData | Setting::FgFinder | Setting::BgColor => {}
            Setting::BgTransparent => self.bg_transparent = !self.bg_transparent,
            Setting::Format => self.format = self.format.prev(),
        }
    }

    fn change_setting_next(&mut self) {
        match self.active_setting() {
            Setting::Style => self.style = self.style.next(),
            Setting::EcLevel => {
                self.ec_level = self.ec_level.next();
                self.regenerate_qr();
            }
            Setting::FgData | Setting::FgFinder | Setting::BgColor => {}
            Setting::BgTransparent => self.bg_transparent = !self.bg_transparent,
            Setting::Format => self.format = self.format.next(),
        }
    }

    fn set_color(&mut self, field: ColorField, color: [u8; 3]) {
        match field {
            ColorField::FgData => self.fg_data = color,
            ColorField::FgFinder => self.fg_finder = color,
            ColorField::Bg => self.bg = color,
        }
    }

    fn activate_setting(&mut self) {
        match self.active_setting() {
            Setting::FgData | Setting::FgFinder | Setting::BgColor => {
                self.editing_color = true;
                self.color_edit_buf.clear();
            }
            Setting::BgTransparent => self.bg_transparent = !self.bg_transparent,
            Setting::Style => self.style = self.style.next(),
            Setting::EcLevel => {
                self.ec_level = self.ec_level.next();
                self.regenerate_qr();
            }
            Setting::Format => self.format = self.format.next(),
        }
    }

    fn handle_color_edit_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.editing_color = false;
                self.color_edit_buf.clear();
            }
            KeyCode::Enter => {
                self.apply_color_edit();
                self.editing_color = false;
            }
            KeyCode::Backspace => {
                self.color_edit_buf.pop();
            }
            KeyCode::Char(c) if c.is_ascii_hexdigit() && self.color_edit_buf.len() < 6 => {
                self.color_edit_buf.push(c.to_ascii_uppercase());
                if self.color_edit_buf.len() == 6 {
                    self.apply_color_edit();
                    self.editing_color = false;
                }
            }
            _ => {}
        }
    }

    fn apply_color_edit(&mut self) {
        if let Some(color) = parse_hex_color(&self.color_edit_buf) {
            let field = match self.active_setting() {
                Setting::FgData => ColorField::FgData,
                Setting::FgFinder => ColorField::FgFinder,
                Setting::BgColor => ColorField::Bg,
                _ => return,
            };
            self.set_color(field, color);
        }
        self.color_edit_buf.clear();
    }

    fn regenerate_qr(&mut self) {
        if self.input.is_empty() {
            self.qr_matrix = None;
        } else {
            self.qr_matrix = qr::generate(&self.input, self.ec_level);
        }
    }

    fn handle_export_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.screen = Screen::Preview;
                self.message = None;
            }
            KeyCode::Enter => self.do_export(),
            KeyCode::Char(c) => self.export_path.push(c),
            KeyCode::Backspace => {
                self.export_path.pop();
            }
            _ => {}
        }
    }

    fn do_export(&mut self) {
        let Some(ref matrix) = self.qr_matrix else {
            return;
        };

        let config = export::ExportConfig {
            style: self.style,
            fg_data: self.fg_data,
            fg_finder: self.fg_finder,
            bg: self.bg,
            transparent: self.bg_transparent,
            format: self.format,
        };

        let path = if self.export_path.is_empty() {
            self.default_export_path()
        } else {
            self.export_path.clone()
        };

        match export::export(matrix, &config, &path) {
            Ok(()) => {
                self.message = Some((format!("Saved to {path}"), false));
                self.screen = Screen::Preview;
            }
            Err(e) => {
                self.message = Some((format!("Export failed: {e}"), true));
            }
        }
    }
}

#[derive(Clone, Copy)]
enum ColorField {
    FgData,
    FgFinder,
    Bg,
}

fn parse_hex_color(hex: &str) -> Option<[u8; 3]> {
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some([r, g, b])
}
