// * the grid of character cells: what a terminal shows and what the controls are written on
use crate::util::Rgb;

pub mod glyph {
    pub const FULL: u8 = 1;
    pub const UPPER: u8 = 2;
    pub const LOWER: u8 = 3;
    pub const LIGHT: u8 = 4;
    pub const MEDIUM: u8 = 5;
    pub const DARK: u8 = 6;
    pub const DOT: u8 = 7;
    pub const LEFT: u8 = 8;
    pub const RIGHT: u8 = 9;
    pub const UP: u8 = 10;
    pub const DOWN: u8 = 11;
}

pub fn glyph_char(code: u8) -> char {
    match code {
        glyph::FULL => '█',
        glyph::UPPER => '▀',
        glyph::LOWER => '▄',
        glyph::LIGHT => '░',
        glyph::MEDIUM => '▒',
        glyph::DARK => '▓',
        glyph::DOT => '·',
        glyph::LEFT => '←',
        glyph::RIGHT => '→',
        glyph::UP => '↑',
        glyph::DOWN => '↓',
        33..=126 => code as char,
        _ => ' ',
    }
}

// * the code a character of a text is written with: an arrow or plain ASCII, anything else is a space
fn glyph_code(character: char) -> u8 {
    match character {
        '←' => glyph::LEFT,
        '→' => glyph::RIGHT,
        '↑' => glyph::UP,
        '↓' => glyph::DOWN,
        '!'..='~' => character as u8,
        _ => b' ',
    }
}

// * 8 bytes = two RGBA texels, uploaded to WebGL as is
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub glyph: u8,
    pub foreground: Rgb,
    pub background: Rgb,
    _padding: u8,
}

impl Cell {
    pub const fn new(glyph: u8, foreground: Rgb, background: Rgb) -> Cell {
        Cell {
            glyph,
            foreground,
            background,
            _padding: 0,
        }
    }
}

pub struct Frame {
    pub width: i32,
    pub height: i32,
    pub cells: Vec<Cell>,
}

impl Frame {
    pub fn new(width: i32, height: i32) -> Frame {
        let mut frame = Frame {
            width: 0,
            height: 0,
            cells: Vec::new(),
        };
        frame.resize(width, height);
        frame
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.cells = vec![Cell::new(b' ', Rgb::WHITE, Rgb::BLACK); (self.width * self.height) as usize];
    }

    pub fn clear(&mut self) {
        self.cells.fill(Cell::new(b' ', Rgb::WHITE, Rgb::BLACK));
    }

    pub fn at(&mut self, x: i32, y: i32) -> Option<&mut Cell> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        self.cells.get_mut((y * self.width + x) as usize)
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Cell> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        self.cells.get((y * self.width + x) as usize).copied()
    }

    pub fn background(&mut self, x: i32, y: i32, color: Rgb) {
        if let Some(cell) = self.at(x, y) {
            cell.glyph = b' ';
            cell.background = color;
        }
    }

    pub fn blend(&mut self, x: i32, y: i32, color: Rgb, alpha: f32) {
        if alpha <= 0.0 {
            return;
        }
        if let Some(cell) = self.at(x, y) {
            cell.background = cell.background.lerp(color, alpha);
            cell.foreground = cell.foreground.lerp(color, alpha);
        }
    }

    pub fn put(&mut self, x: i32, y: i32, glyph: u8, foreground: Rgb) {
        if let Some(cell) = self.at(x, y) {
            cell.glyph = glyph;
            cell.foreground = foreground;
        }
    }

    // * writes one cell for each character and returns the column after the last
    pub fn text(&mut self, x: i32, y: i32, text: &str, foreground: Rgb) -> i32 {
        let mut column = x;
        for character in text.chars() {
            self.put(column, y, glyph_code(character), foreground);
            column += 1;
        }
        column
    }

    pub fn sprite(&mut self, x: i32, y: i32, rows: &[&str], foreground: Rgb) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, byte) in row.bytes().enumerate() {
                if byte != b' ' {
                    self.put(x + dx as i32, y + dy as i32, byte, foreground);
                }
            }
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        // * Cell is repr(C): 8 bytes of u8, none left uninitialized
        unsafe { std::slice::from_raw_parts(self.cells.as_ptr().cast(), self.cells.len() * 8) }
    }
}

impl Frame {
    // * redraw every cell as a colored ASCII ramp character
    pub fn asciify(&mut self) {
        const RAMP: &[u8] = b" .:-=+*#%@";
        for cell in self.cells.iter_mut() {
            let base = match cell.glyph {
                b' ' => cell.background,
                glyph::FULL => cell.foreground,
                glyph::UPPER | glyph::LOWER | glyph::LIGHT | glyph::MEDIUM | glyph::DARK => {
                    cell.background.lerp(cell.foreground, 0.5)
                }
                _ => {
                    cell.background = cell.background.scale(0.3);
                    continue;
                }
            };
            let i = ((base.luma() / 255.0).sqrt() * 1.3 * (RAMP.len() - 1) as f32).round() as usize;
            let foreground = base.scale(1.9).lerp(Rgb::WHITE, 0.06);
            *cell = Cell::new(RAMP[i.clamp(1, RAMP.len() - 1)], foreground, base.scale(0.4));
        }
    }
}
