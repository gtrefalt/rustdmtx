pub mod ascii;
pub mod placement;

use crate::image::{Image, ImagePacking};
use crate::message::Message;
use crate::reedsol::ReedSolomon;
use crate::types::{Scheme, SymbolSize, MODULE_DATA, MODULE_ON_RGB};

pub struct Encoder {
    pub method: i32,
    pub scheme: Scheme,
    pub size_idx_request: SymbolSize,
    pub margin_size: usize,
    pub module_size: usize,
    pub pixel_packing: ImagePacking,
    pub image_flip: bool,
    pub row_pad_bytes: usize,
    pub message: Option<Message>,
    pub image: Option<Image>,
}

impl Encoder {
    pub fn new() -> Self {
        Self {
            method: 0,
            scheme: Scheme::Ascii,
            size_idx_request: SymbolSize::SquareAuto,
            margin_size: 10,
            module_size: 5,
            pixel_packing: ImagePacking::Rgb24bpp,
            image_flip: false,
            row_pad_bytes: 0,
            message: None,
            image: None,
        }
    }

    pub fn encode(&mut self, data: &[u8]) -> Result<(), ()> {
        // 1. Determine size
        let size = if self.size_idx_request == SymbolSize::SquareAuto {
            find_best_square_size(data.len()).ok_or(())?
        } else {
            // Check if requested size fits
            if (data.len() as i32) > self.size_idx_request.symbol_data_words() {
                return Err(());
            }
            self.size_idx_request
        };

        // 2. Create Message
        let mut msg = Message::new(size, 0);

        // 3. Encode Data (ASCII only for MVP)
        // This writes to msg.code[0..data_len]
        ascii::encode_ascii(&mut msg, data, size)?;

        // 4. Generate ECC
        ReedSolomon::encode(&mut msg.code, size)?;

        // 5. Place Modules
        placement::place_modules(&mut msg, size);

        self.message = Some(msg);

        // 6. Render Image
        self.render(size)?;

        Ok(())
    }

    fn render(&mut self, size: SymbolSize) -> Result<(), ()> {
        let msg = self.message.as_ref().ok_or(())?;

        let symbol_rows = size.symbol_rows() as usize;
        let symbol_cols = size.symbol_cols() as usize;

        let width = 2 * self.margin_size + symbol_cols * self.module_size;
        let height = 2 * self.margin_size + symbol_rows * self.module_size;

        let mut img = Image::new(width, height, self.pixel_packing);

        // Fill white (assuming white background)
        img.data.fill(255);

        // Draw modules
        println!("DEBUG: Barcode Geometry:");
        println!("  Margin: {}", self.margin_size);
        println!("  Module Size: {}", self.module_size);
        println!("  Symbol Rows: {}", symbol_rows);
        println!("  Symbol Cols: {}", symbol_cols);

        let p00_x = self.margin_size;
        let p00_y = self.margin_size;
        let p10_x = self.margin_size + symbol_cols * self.module_size; // Wait, p10 is (MaxCol, 0)? No.
                                                                       // Let's define corners in Image Pixel Coords (0,0 is Top-Left usually in output png).
                                                                       // My Image struct uses 0,0 Bottom-Left logic internally?
                                                                       // "r=0 is bottom".
                                                                       // "px_y_start = margin + r * module_size".
                                                                       // So r=0 -> y=margin.
                                                                       // If Image logic is Bottom-Up.

        // p00 (Bottom-Left of symbol): r=0, c=0.
        // x = margin. y = margin.

        // p10 (Bottom-Right of symbol?): r=0, c=cols.
        // x = margin + cols*mod. y = margin.

        // p01 (Top-Left of symbol?): r=rows, c=0.
        // x = margin. y = margin + rows*mod.

        // p11 (Top-Right):
        // x = margin + cols*mod. y = margin + rows*mod.

        println!(
            "  p00 (Bottom-Left Logical): ({}, {})",
            self.margin_size, self.margin_size
        );
        println!(
            "  p10 (Bottom-Right Logical): ({}, {})",
            self.margin_size + symbol_cols * self.module_size,
            self.margin_size
        );
        println!(
            "  p01 (Top-Left Logical): ({}, {})",
            self.margin_size,
            self.margin_size + symbol_rows * self.module_size
        );
        println!(
            "  p11 (Top-Right Logical): ({}, {})",
            self.margin_size + symbol_cols * self.module_size,
            self.margin_size + symbol_rows * self.module_size
        );

        for r in 0..symbol_rows {
            for c in 0..symbol_cols {
                let status = get_symbol_module_status(msg, size, r, c);
                if (status & MODULE_ON_RGB) != 0 {
                    // Draw Module (Black)
                    let px_x_start = self.margin_size + c * self.module_size;
                    let px_y_start = self.margin_size + r * self.module_size; // r=0 is bottom

                    for py in 0..self.module_size {
                        for px in 0..self.module_size {
                            // In libdmtx coordinate 0,0 is bottom-left.
                            // Image struct handles flip.
                            // Here we map logical r,c to pixel coords.
                            // If r=0 is bottom, then we draw at margin + 0.

                            // Black (0,0,0) for ON
                            img.set_pixel_value(px_x_start + px, px_y_start + py, 0, 0)?;
                            img.set_pixel_value(px_x_start + px, px_y_start + py, 1, 0)?;
                            img.set_pixel_value(px_x_start + px, px_y_start + py, 2, 0)?;
                        }
                    }
                }
            }
        }

        self.image = Some(img);
        Ok(())
    }
}

fn find_best_square_size(data_len: usize) -> Option<SymbolSize> {
    let sizes = [
        SymbolSize::Square10,
        SymbolSize::Square12,
        SymbolSize::Square14,
        SymbolSize::Square16,
        SymbolSize::Square18,
        SymbolSize::Square20,
        SymbolSize::Square22,
        SymbolSize::Square24,
        SymbolSize::Square26,
        SymbolSize::Square32,
        SymbolSize::Square36,
        SymbolSize::Square40,
        SymbolSize::Square44,
        SymbolSize::Square48,
        SymbolSize::Square52,
        SymbolSize::Square64,
        SymbolSize::Square72,
        SymbolSize::Square80,
        SymbolSize::Square88,
        SymbolSize::Square96,
        SymbolSize::Square104,
        SymbolSize::Square120,
        SymbolSize::Square132,
        SymbolSize::Square144,
    ];

    for size in sizes {
        // Simple check: data_len + 1 (pad) <= capacity
        // ASCII encoding is roughly 1 byte per char.
        // We might need padding byte.
        if (data_len + 1) as i32 <= size.symbol_data_words() {
            return Some(size);
        }
    }
    None
}

fn get_symbol_module_status(
    message: &Message,
    size: SymbolSize,
    symbol_row: usize,
    symbol_col: usize,
) -> u8 {
    let data_region_rows = size.data_region_rows() as usize;
    let data_region_cols = size.data_region_cols() as usize;
    let symbol_rows = size.symbol_rows() as usize;
    let mapping_cols = (size.data_region_cols() * size.horiz_data_regions()) as usize;

    // symbolRow 0 is the bottom row in "symbol coordinates" (the L-shape solid line)
    // Libdmtx uses 0 at bottom.

    let symbol_row_reverse = symbol_rows - 1 - symbol_row;

    // Mapping to data region
    let mapping_row = symbol_row_reverse as isize
        - 1
        - 2 * (symbol_row_reverse as isize / (data_region_rows as isize + 2));
    let mapping_col =
        symbol_col as isize - 1 - 2 * (symbol_col as isize / (data_region_cols as isize + 2));

    // Solid portion of alignment patterns
    if symbol_row % (data_region_rows + 2) == 0 || symbol_col % (data_region_cols + 2) == 0 {
        return MODULE_ON_RGB; // !Data
    }

    // Horizontal calibration bars (Top of region)
    if (symbol_row + 1) % (data_region_rows + 2) == 0 {
        return if (symbol_col & 1) != 0 {
            0
        } else {
            MODULE_ON_RGB
        };
    }

    // Vertical calibration bars (Right of region)
    if (symbol_col + 1) % (data_region_cols + 2) == 0 {
        return if (symbol_row & 1) != 0 {
            0
        } else {
            MODULE_ON_RGB
        };
    }

    // Data modules
    if mapping_row >= 0 && mapping_col >= 0 {
        let idx = mapping_row as usize * mapping_cols + mapping_col as usize;
        if idx < message.array.len() {
            return message.array[idx] | MODULE_DATA;
        }
    }

    0
}
