use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
    AutoFast = -2,
    AutoBest = -1,
    Ascii = 0,
    C40,
    Text,
    X12,
    Edifact,
    Base256,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolShape {
    Auto = -1,
    Square = 0,
    Rect = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolSize {
    RectAuto = -3,
    SquareAuto = -2,
    ShapeAuto = -1,
    Square10 = 0,
    Square12,
    Square14,
    Square16,
    Square18,
    Square20,
    Square22,
    Square24,
    Square26,
    Square32,
    Square36,
    Square40,
    Square44,
    Square48,
    Square52,
    Square64,
    Square72,
    Square80,
    Square88,
    Square96,
    Square104,
    Square120,
    Square132,
    Square144,
    Rect8x18,
    Rect8x32,
    Rect12x26,
    Rect12x36,
    Rect16x36,
    Rect16x48,
}

impl TryFrom<i32> for SymbolSize {
    type Error = (); // Or a more specific error type

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            -3 => Ok(SymbolSize::RectAuto),
            -2 => Ok(SymbolSize::SquareAuto),
            -1 => Ok(SymbolSize::ShapeAuto),
            0 => Ok(SymbolSize::Square10),
            1 => Ok(SymbolSize::Square12),
            2 => Ok(SymbolSize::Square14),
            3 => Ok(SymbolSize::Square16),
            4 => Ok(SymbolSize::Square18),
            5 => Ok(SymbolSize::Square20),
            6 => Ok(SymbolSize::Square22),
            7 => Ok(SymbolSize::Square24),
            8 => Ok(SymbolSize::Square26),
            9 => Ok(SymbolSize::Square32),
            10 => Ok(SymbolSize::Square36),
            11 => Ok(SymbolSize::Square40),
            12 => Ok(SymbolSize::Square44),
            13 => Ok(SymbolSize::Square48),
            14 => Ok(SymbolSize::Square52),
            15 => Ok(SymbolSize::Square64),
            16 => Ok(SymbolSize::Square72),
            17 => Ok(SymbolSize::Square80),
            18 => Ok(SymbolSize::Square88),
            19 => Ok(SymbolSize::Square96),
            20 => Ok(SymbolSize::Square104),
            21 => Ok(SymbolSize::Square120),
            22 => Ok(SymbolSize::Square132),
            23 => Ok(SymbolSize::Square144),
            24 => Ok(SymbolSize::Rect8x18),
            25 => Ok(SymbolSize::Rect8x32),
            26 => Ok(SymbolSize::Rect12x26),
            27 => Ok(SymbolSize::Rect12x36),
            28 => Ok(SymbolSize::Rect16x36),
            29 => Ok(SymbolSize::Rect16x48),
            _ => Err(()), // Invalid value
        }
    }
}

impl SymbolSize {
    pub const fn symbol_rows(&self) -> i32 {
        match self {
            Self::Square10 => 10,
            Self::Square12 => 12,
            Self::Square14 => 14,
            Self::Square16 => 16,
            Self::Square18 => 18,
            Self::Square20 => 20,
            Self::Square22 => 22,
            Self::Square24 => 24,
            Self::Square26 => 26,
            Self::Square32 => 32,
            Self::Square36 => 36,
            Self::Square40 => 40,
            Self::Square44 => 44,
            Self::Square48 => 48,
            Self::Square52 => 52,
            Self::Square64 => 64,
            Self::Square72 => 72,
            Self::Square80 => 80,
            Self::Square88 => 88,
            Self::Square96 => 96,
            Self::Square104 => 104,
            Self::Square120 => 120,
            Self::Square132 => 132,
            Self::Square144 => 144,
            Self::Rect8x18 => 8,
            Self::Rect8x32 => 8,
            Self::Rect12x26 => 12,
            Self::Rect12x36 => 12,
            Self::Rect16x36 => 16,
            Self::Rect16x48 => 16,
            _ => 0,
        }
    }

    pub const fn symbol_cols(&self) -> i32 {
        match self {
            Self::Square10 => 10,
            Self::Square12 => 12,
            Self::Square14 => 14,
            Self::Square16 => 16,
            Self::Square18 => 18,
            Self::Square20 => 20,
            Self::Square22 => 22,
            Self::Square24 => 24,
            Self::Square26 => 26,
            Self::Square32 => 32,
            Self::Square36 => 36,
            Self::Square40 => 40,
            Self::Square44 => 44,
            Self::Square48 => 48,
            Self::Square52 => 52,
            Self::Square64 => 64,
            Self::Square72 => 72,
            Self::Square80 => 80,
            Self::Square88 => 88,
            Self::Square96 => 96,
            Self::Square104 => 104,
            Self::Square120 => 120,
            Self::Square132 => 132,
            Self::Square144 => 144,
            Self::Rect8x18 => 18,
            Self::Rect8x32 => 32,
            Self::Rect12x26 => 26,
            Self::Rect12x36 => 36,
            Self::Rect16x36 => 36,
            Self::Rect16x48 => 48,
            _ => 0,
        }
    }

    pub const fn block_error_words(&self) -> i32 {
        match self {
            Self::Square10 => 5,
            Self::Square12 => 7,
            Self::Square14 => 10,
            Self::Square16 => 12,
            Self::Square18 => 14,
            Self::Square20 => 18,
            Self::Square22 => 20,
            Self::Square24 => 24,
            Self::Square26 => 28,
            Self::Square32 => 36,
            Self::Square36 => 42,
            Self::Square40 => 48,
            Self::Square44 => 56,
            Self::Square48 => 68,
            Self::Square52 => 42,
            Self::Square64 => 56,
            Self::Square72 => 36,
            Self::Square80 => 48,
            Self::Square88 => 56,
            Self::Square96 => 68,
            Self::Square104 => 56,
            Self::Square120 => 68,
            Self::Square132 => 62,
            Self::Square144 => 62,
            Self::Rect8x18 => 7,
            Self::Rect8x32 => 11,
            Self::Rect12x26 => 14,
            Self::Rect12x36 => 18,
            Self::Rect16x36 => 24,
            Self::Rect16x48 => 28,
            _ => 0,
        }
    }

    pub const fn interleaved_blocks(&self) -> i32 {
        match self {
            Self::Square10 => 1,
            Self::Square12 => 1,
            Self::Square14 => 1,
            Self::Square16 => 1,
            Self::Square18 => 1,
            Self::Square20 => 1,
            Self::Square22 => 1,
            Self::Square24 => 1,
            Self::Square26 => 1,
            Self::Square32 => 1,
            Self::Square36 => 1,
            Self::Square40 => 1,
            Self::Square44 => 1,
            Self::Square48 => 1,
            Self::Square52 => 2,
            Self::Square64 => 2,
            Self::Square72 => 4,
            Self::Square80 => 4,
            Self::Square88 => 4,
            Self::Square96 => 4,
            Self::Square104 => 6,
            Self::Square120 => 6,
            Self::Square132 => 8,
            Self::Square144 => 10,
            Self::Rect8x18 => 1,
            Self::Rect8x32 => 1,
            Self::Rect12x26 => 1,
            Self::Rect12x36 => 1,
            Self::Rect16x36 => 1,
            Self::Rect16x48 => 1,
            _ => 1,
        }
    }

    pub const fn symbol_data_words(&self) -> i32 {
        match self {
            Self::Square10 => 3,
            Self::Square12 => 5,
            Self::Square14 => 8,
            Self::Square16 => 12,
            Self::Square18 => 18,
            Self::Square20 => 22,
            Self::Square22 => 30,
            Self::Square24 => 36,
            Self::Square26 => 44,
            Self::Square32 => 62,
            Self::Square36 => 86,
            Self::Square40 => 114,
            Self::Square44 => 144,
            Self::Square48 => 174,
            Self::Square52 => 204,
            Self::Square64 => 280,
            Self::Square72 => 368,
            Self::Square80 => 456,
            Self::Square88 => 576,
            Self::Square96 => 696,
            Self::Square104 => 816,
            Self::Square120 => 1050,
            Self::Square132 => 1304,
            Self::Square144 => 1558,
            Self::Rect8x18 => 5,
            Self::Rect8x32 => 10,
            Self::Rect12x26 => 16,
            Self::Rect12x36 => 22,
            Self::Rect16x36 => 32,
            Self::Rect16x48 => 49,
            _ => 0,
        }
    }

    pub const fn data_region_rows(&self) -> i32 {
        match self {
            Self::Square10 => 8,
            Self::Square12 => 10,
            Self::Square14 => 12,
            Self::Square16 => 14,
            Self::Square18 => 16,
            Self::Square20 => 18,
            Self::Square22 => 20,
            Self::Square24 => 22,
            Self::Square26 => 24,
            Self::Square32 => 14,
            Self::Square36 => 16,
            Self::Square40 => 18,
            Self::Square44 => 20,
            Self::Square48 => 22,
            Self::Square52 => 24,
            Self::Square64 => 14,
            Self::Square72 => 16,
            Self::Square80 => 18,
            Self::Square88 => 20,
            Self::Square96 => 22,
            Self::Square104 => 24,
            Self::Square120 => 18,
            Self::Square132 => 20,
            Self::Square144 => 22,
            Self::Rect8x18 => 6,
            Self::Rect8x32 => 6,
            Self::Rect12x26 => 10,
            Self::Rect12x36 => 10,
            Self::Rect16x36 => 14,
            Self::Rect16x48 => 14,
            _ => 0,
        }
    }

    pub const fn data_region_cols(&self) -> i32 {
        match self {
            Self::Square10 => 8,
            Self::Square12 => 10,
            Self::Square14 => 12,
            Self::Square16 => 14,
            Self::Square18 => 16,
            Self::Square20 => 18,
            Self::Square22 => 20,
            Self::Square24 => 22,
            Self::Square26 => 24,
            Self::Square32 => 14,
            Self::Square36 => 16,
            Self::Square40 => 18,
            Self::Square44 => 20,
            Self::Square48 => 22,
            Self::Square52 => 24,
            Self::Square64 => 14,
            Self::Square72 => 16,
            Self::Square80 => 18,
            Self::Square88 => 20,
            Self::Square96 => 22,
            Self::Square104 => 24,
            Self::Square120 => 18,
            Self::Square132 => 20,
            Self::Square144 => 22,
            Self::Rect8x18 => 16,
            Self::Rect8x32 => 14,
            Self::Rect12x26 => 24,
            Self::Rect12x36 => 16,
            Self::Rect16x36 => 16,
            Self::Rect16x48 => 22,
            _ => 0,
        }
    }

    pub const fn horiz_data_regions(&self) -> i32 {
        match self {
            Self::Square10 => 1,
            Self::Square12 => 1,
            Self::Square14 => 1,
            Self::Square16 => 1,
            Self::Square18 => 1,
            Self::Square20 => 1,
            Self::Square22 => 1,
            Self::Square24 => 1,
            Self::Square26 => 1,
            Self::Square32 => 2,
            Self::Square36 => 2,
            Self::Square40 => 2,
            Self::Square44 => 2,
            Self::Square48 => 2,
            Self::Square52 => 2,
            Self::Square64 => 4,
            Self::Square72 => 4,
            Self::Square80 => 4,
            Self::Square88 => 4,
            Self::Square96 => 4,
            Self::Square104 => 4,
            Self::Square120 => 6,
            Self::Square132 => 6,
            Self::Square144 => 6,
            Self::Rect8x18 => 1,
            Self::Rect8x32 => 2,
            Self::Rect12x26 => 1,
            Self::Rect12x36 => 2,
            Self::Rect16x36 => 2,
            Self::Rect16x48 => 2,
            _ => 1,
        }
    }

    pub const fn vert_data_regions(&self) -> i32 {
        if matches!(
            self,
            Self::Rect8x18
                | Self::Rect8x32
                | Self::Rect12x26
                | Self::Rect12x36
                | Self::Rect16x36
                | Self::Rect16x48
        ) {
            1
        } else {
            self.horiz_data_regions()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    None = 0,
    Up = 1 << 0,
    Left = 1 << 1,
    Down = 1 << 2,
    Right = 1 << 3,
}

impl Direction {
    pub fn from_i32(val: i32) -> Self {
        match val {
            1 => Direction::Up,
            2 => Direction::Left,
            4 => Direction::Down,
            8 => Direction::Right,
            _ => Direction::None,
        }
    }
}

bitflags::bitflags! {
    pub struct DirectionFlags: u8 {
        const NONE = 0;
        const UP = 1 << 0;
        const LEFT = 1 << 1;
        const DOWN = 1 << 2;
        const RIGHT = 1 << 3;
        const HORIZONTAL = Self::LEFT.bits() | Self::RIGHT.bits();
        const VERTICAL = Self::UP.bits() | Self::DOWN.bits();
        const RIGHT_UP = Self::RIGHT.bits() | Self::UP.bits();
        const LEFT_DOWN = Self::LEFT.bits() | Self::DOWN.bits();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolAttribute {
    SymbolRows,
    SymbolCols,
    MappingMatrixRows,
    MappingMatrixCols,
    DataWords,
    EccWords,
    TotalWords,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Top = 0x01 << 0,
    Bottom = 0x01 << 1,
    Left = 0x01 << 2,
    Right = 0x01 << 3,
}

pub fn get_symbol_attribute(attrib: SymbolAttribute, size_idx: SymbolSize) -> i32 {
    match attrib {
        SymbolAttribute::SymbolRows => size_idx.symbol_rows(),
        SymbolAttribute::SymbolCols => size_idx.symbol_cols(),
        SymbolAttribute::MappingMatrixRows => {
            size_idx.data_region_rows() * size_idx.vert_data_regions()
        }
        SymbolAttribute::MappingMatrixCols => {
            size_idx.data_region_cols() * size_idx.horiz_data_regions()
        }
        SymbolAttribute::DataWords => size_idx.symbol_data_words(),
        SymbolAttribute::EccWords => size_idx.block_error_words(), // This is actually block_error_words
        SymbolAttribute::TotalWords => size_idx.symbol_data_words() + size_idx.block_error_words(),
    }
}

pub type DmtxPassFail = Result<(), ()>;

#[derive(Debug, Clone, Copy)]
pub struct DmtxTime {
    pub sec: i64,
    pub usec: u32,
}

impl DmtxTime {
    pub fn now() -> Self {
        let start = SystemTime::now();
        let since_the_epoch = start
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards");
        Self {
            sec: since_the_epoch.as_secs() as i64,
            usec: since_the_epoch.subsec_micros(),
        }
    }

    pub fn add_msec(&self, msec: i64) -> Self {
        let mut sec = self.sec + (msec / 1000);
        let mut usec = self.usec as i64 + (msec % 1000) * 1000;

        if usec >= 1_000_000 {
            sec += 1;
            usec -= 1_000_000;
        }

        Self {
            sec,
            usec: usec as u32,
        }
    }
}

// Constants
pub const UNDEFINED: i32 = -1;
pub const MODULE_OFF: u8 = 0x00;
pub const MODULE_ON_RED: u8 = 0x01;
pub const MODULE_ON_GREEN: u8 = 0x02;
pub const MODULE_ON_BLUE: u8 = 0x04;
pub const MODULE_ON_RGB: u8 = 0x07;
pub const MODULE_ON: u8 = 0x07;
pub const MODULE_UNSURE: u8 = 0x08;
pub const MODULE_ASSIGNED: u8 = 0x10;
pub const MODULE_VISITED: u8 = 0x20;
pub const MODULE_DATA: u8 = 0x40;
