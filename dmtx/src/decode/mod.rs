pub mod region;
pub mod scan;
pub mod scheme;

use crate::decode::region::Region;
use crate::decode::scan::ScanGrid;
use crate::image::Image;
use crate::message::Message;
use crate::types::DmtxTime;

pub struct Decoder {
    image: Image,
    scan_grid: ScanGrid,
    options: DecodeOptions,
    cache: Vec<u8>, // Cache for pixel status (visited, etc.)
}

pub struct DecodeOptions {
    pub edge_min: i32,
    pub edge_max: i32,
    pub scan_gap: i32,
    pub square_devn: f64,
    pub size_idx_expected: i32,
    pub edge_thresh: i32,
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
    pub scale: i32,
}

impl Default for DecodeOptions {
    fn default() -> Self {
        Self {
            edge_min: 0,
            edge_max: 0,
            scan_gap: 1,
            square_devn: 0.0,
            size_idx_expected: -1, // Auto
            edge_thresh: 10,
            x_min: 0,
            x_max: 0,
            y_min: 0,
            y_max: 0,
            scale: 1,
        }
    }
}

impl Decoder {
    pub fn new(image: Image) -> Self {
        let opts = DecodeOptions::default();
        let scan_grid = ScanGrid::new(&image, &opts);
        let cache = vec![0u8; image.width * image.height];

        Self {
            image,
            scan_grid,
            options: opts,
            cache,
        }
    }

    pub fn get_next_region(&mut self, _timeout: Option<DmtxTime>) -> Option<Region> {
        while let Some((x, y)) = self.scan_grid.pop_grid_location() {
            let cache_idx = self.get_cache_index(x as usize, y as usize)?;
            if (self.cache[cache_idx] & 0x80) != 0 {
                continue;
            }

            if let Some(reg) = self.scan_pixel(x, y) {
                return Some(reg);
            }
        }
        None
    }

    fn get_cache_index(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.image.width || y >= self.image.height {
            return None;
        }
        Some(y * self.image.width + x)
    }

    fn scan_pixel(&mut self, x: i32, y: i32) -> Option<Region> {
        let loc = crate::decode::region::PixelLoc { x, y };

        // 1. Seek Edge
        let _flow_begin =
            crate::decode::region::seek_edge(&self.image, loc, self.options.edge_thresh)?;

        if let Some(idx) = self.get_cache_index(x as usize, y as usize) {
            self.cache[idx] |= 0x80;
        }

        None
    }

    pub fn populate_array(&self, region: &mut Region, msg: &mut Message) {
        for r in 0..region.mapping_rows {
            for c in 0..region.mapping_cols {
                let data_region_rows = region.size_idx.data_region_rows();
                let data_region_cols = region.size_idx.data_region_cols();

                let region_row = r / data_region_rows;
                let region_col = c / data_region_cols;

                let symbol_row = r + 1 + (2 * region_row);
                let symbol_col = c + 1 + (2 * region_col);

                let color = self.read_module_color(region, symbol_row, symbol_col);
                let is_on = color < 128; // Assuming 0=Black=On

                if is_on {
                    let idx = (r * region.mapping_cols + c) as usize;
                    if idx < msg.array.len() {
                        msg.array[idx] = crate::types::MODULE_ON_RGB;
                    }
                }
            }
        }
    }

    fn read_module_color(&self, region: &Region, symbol_row: i32, symbol_col: i32) -> i32 {
        let symbol_rows = region.symbol_rows;
        let symbol_cols = region.symbol_cols;

        let p_x = (1.0 / symbol_cols as f64) * (symbol_col as f64 + 0.5);
        let p_y = (1.0 / symbol_rows as f64) * (symbol_row as f64 + 0.5);

        let p = crate::geometry::Vector2::new(p_x, p_y);
        let p_raw = region.fit2raw.multiply_vector(&p);

        if let Some(val) =
            self.image
                .get_pixel_value(p_raw.x.round() as usize, p_raw.y.round() as usize, 0)
        {
            val as i32
        } else {
            255
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::decode::region::Region;
    use crate::decode::Decoder;
    use crate::encode::ascii;
    use crate::encode::placement;
    use crate::geometry::{Matrix3, Vector2};
    use crate::image::{Image, ImagePacking};
    use crate::message::Message;
    use crate::reedsol::ReedSolomon;
    use crate::types::SymbolSize;

    #[test]
    fn test_perfect_region_decode() {
        // 1. Create a perfect image from encoded data
        let text = b"ABC"; // Fits in Square10 (3 data words)
        let size = SymbolSize::Square10;
        let mut msg_enc = Message::new(size, 0);

        ascii::encode_ascii(&mut msg_enc, text, size).unwrap();
        ReedSolomon::encode(&mut msg_enc.code, size).unwrap();
        placement::place_modules(&mut msg_enc, size);

        let margin = 2;
        let module_size = 1;
        let symbol_rows = size.symbol_rows() as usize;
        let symbol_cols = size.symbol_cols() as usize;
        let width = 2 * margin + symbol_cols * module_size;
        let height = 2 * margin + symbol_rows * module_size;

        let mut img = Image::new(width, height, ImagePacking::K8bpp);
        img.data.fill(255); // White background

        let data_cols = size.data_region_cols() as usize;

        for r in 0..symbol_rows {
            for c in 0..symbol_cols {
                let mut module_on = false;

                if r == 0 || c == 0 {
                    module_on = true;
                } else if r == symbol_rows - 1 {
                    module_on = (c % 2) == 0;
                } else if c == symbol_cols - 1 {
                    module_on = (r % 2) != 0;
                } else {
                    let map_r = r - 1;
                    let map_c = c - 1;
                    let idx = map_r * data_cols + map_c;
                    if (msg_enc.array[idx] & crate::types::MODULE_ON_RGB) != 0 {
                        module_on = true;
                    }
                }

                if module_on {
                    let px_x = margin + c * module_size;
                    let px_y = margin + r * module_size;
                    img.set_pixel_value(px_x, px_y, 0, 0).unwrap();
                }
            }
        }

        let decoder = Decoder::new(img);

        let mut region = Region::new(
            size,
            Vector2::new(0.0, 0.0),
            Vector2::new(0.0, 0.0),
            Vector2::new(0.0, 0.0),
            Vector2::new(0.0, 0.0),
        )
        .unwrap();

        let scale_x = (symbol_cols * module_size) as f64;
        let scale_y = (symbol_rows * module_size) as f64;

        let mut fit2raw = Matrix3::identity();
        fit2raw.translate(margin as f64, margin as f64);
        fit2raw.scale(scale_x, scale_y);

        region.fit2raw = fit2raw;

        let mut msg_dec = Message::new(size, 0);
        decoder.populate_array(&mut region, &mut msg_dec);

        for i in 0..msg_enc.array.len() {
            let enc_on = (msg_enc.array[i] & crate::types::MODULE_ON_RGB) != 0;
            let dec_on = (msg_dec.array[i] & crate::types::MODULE_ON_RGB) != 0;
            assert_eq!(enc_on, dec_on, "Module mismatch at index {}", i);
        }

        println!("Perfect region integration test passed!");
    }
}
