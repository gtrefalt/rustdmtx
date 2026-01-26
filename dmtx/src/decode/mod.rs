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
    cache: Vec<u8>,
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
            size_idx_expected: -1,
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
        let flow_begin =
            crate::decode::region::seek_edge(&self.image, loc, self.options.edge_thresh)?;
        self.matrix_region_seek(flow_begin)
    }

    fn matrix_region_seek(&self, flow_begin: crate::decode::region::PointFlow) -> Option<Region> {
        let p1 = crate::decode::region::trail_blaze(&self.image, flow_begin, 1000, 1);
        let p2 = crate::decode::region::trail_blaze(&self.image, flow_begin, 1000, -1);

        let dx = p1.loc.x - p2.loc.x;
        let dy = p1.loc.y - p2.loc.y;
        let dist_sq = dx * dx + dy * dy;

        if dist_sq < 64 {
            return None;
        }

        let (corner_opt, p_far, p_new_leg) = self.find_corner_and_legs(p1, p2);

        let (corner, p10, p01) = if let Some(c) = corner_opt {
            (c, p_far, p_new_leg)
        } else {
            let p00 = crate::decode::region::PixelLoc {
                x: std::cmp::min(p1.loc.x, p2.loc.x),
                y: std::cmp::min(p1.loc.y, p2.loc.y),
            };
            let p11 = crate::decode::region::PixelLoc {
                x: std::cmp::max(p1.loc.x, p2.loc.x),
                y: std::cmp::max(p1.loc.y, p2.loc.y),
            };
            let p10 = crate::decode::region::PixelLoc { x: p00.x, y: p11.y };
            let p01 = crate::decode::region::PixelLoc { x: p11.x, y: p00.y };

            let mut reg = Region::new(
                crate::types::SymbolSize::Square10,
                crate::geometry::Vector2::new(0.0, 0.0),
                crate::geometry::Vector2::new(0.0, 0.0),
                crate::geometry::Vector2::new(0.0, 0.0),
                crate::geometry::Vector2::new(0.0, 0.0),
            )?;
            reg.update_corners(p00, p10, p01, p11);
            return Some(reg);
        };

        let v10 = crate::geometry::Vector2::new(
            (p10.loc.x - corner.loc.x) as f64,
            (p10.loc.y - corner.loc.y) as f64,
        );
        let v01 = crate::geometry::Vector2::new(
            (p01.loc.x - corner.loc.x) as f64,
            (p01.loc.y - corner.loc.y) as f64,
        );

        let p11_x = corner.loc.x as f64 + v10.x + v01.x;
        let p11_y = corner.loc.y as f64 + v10.y + v01.y;

        let p11 = crate::decode::region::PixelLoc {
            x: p11_x.round() as i32,
            y: p11_y.round() as i32,
        };

        let mut reg = Region::new(
            crate::types::SymbolSize::Square10,
            crate::geometry::Vector2::new(0.0, 0.0),
            crate::geometry::Vector2::new(0.0, 0.0),
            crate::geometry::Vector2::new(0.0, 0.0),
            crate::geometry::Vector2::new(0.0, 0.0),
        )?;

        // Correct order: p00, p10, p11, p01
        reg.update_corners(corner.loc, p10.loc, p11, p01.loc);

        // Aspect Ratio Check
        let dx1 = (p10.loc.x - corner.loc.x) as f64;
        let dy1 = (p10.loc.y - corner.loc.y) as f64;
        let len1_sq = dx1 * dx1 + dy1 * dy1;

        let dx2 = (p01.loc.x - corner.loc.x) as f64;
        let dy2 = (p01.loc.y - corner.loc.y) as f64;
        let len2_sq = dx2 * dx2 + dy2 * dy2;

        if len1_sq < 1.0 || len2_sq < 1.0 {
            return None;
        }

        let ratio_sq = if len1_sq > len2_sq {
            len1_sq / len2_sq
        } else {
            len2_sq / len1_sq
        };
        if ratio_sq > 36.0 {
            return None;
        }

        let jumps_h = self.count_jumps(p01.loc, p11);
        let jumps_v = self.count_jumps(p10.loc, p11);

        if let Some(size) = self.find_best_size(jumps_h, jumps_v) {
            reg.size_idx = size;
            reg.symbol_rows = size.symbol_rows();
            reg.symbol_cols = size.symbol_cols();
            reg.mapping_rows = size.data_region_rows() * size.vert_data_regions();
            reg.mapping_cols = size.data_region_cols() * size.horiz_data_regions();
        }

        Some(reg)
    }

    fn find_best_size(&self, jumps_h: i32, jumps_v: i32) -> Option<crate::types::SymbolSize> {
        let sizes = [
            crate::types::SymbolSize::Square10,
            crate::types::SymbolSize::Square12,
            crate::types::SymbolSize::Square14,
            crate::types::SymbolSize::Square16,
            crate::types::SymbolSize::Square18,
            crate::types::SymbolSize::Square20,
            crate::types::SymbolSize::Square22,
            crate::types::SymbolSize::Square24,
            crate::types::SymbolSize::Square26,
            crate::types::SymbolSize::Square32,
            crate::types::SymbolSize::Square36,
            crate::types::SymbolSize::Square40,
            crate::types::SymbolSize::Square44,
            crate::types::SymbolSize::Square48,
            crate::types::SymbolSize::Square52,
            crate::types::SymbolSize::Square64,
            crate::types::SymbolSize::Rect8x18,
            crate::types::SymbolSize::Rect8x32,
            crate::types::SymbolSize::Rect12x26,
            crate::types::SymbolSize::Rect12x36,
            crate::types::SymbolSize::Rect16x36,
            crate::types::SymbolSize::Rect16x48,
        ];

        let mut best_size = None;
        let mut min_err = i32::MAX;

        for size in sizes {
            let rows = size.symbol_rows();
            let cols = size.symbol_cols();
            let err_h = (jumps_h - cols).abs();
            let err_v = (jumps_v - rows).abs();
            let err = err_h + err_v;

            if err < min_err {
                min_err = err;
                best_size = Some(size);
            }
        }

        if min_err > 10 {
            return None;
        }
        best_size
    }

    fn count_jumps(
        &self,
        p_start: crate::decode::region::PixelLoc,
        p_end: crate::decode::region::PixelLoc,
    ) -> i32 {
        let dx = p_end.x - p_start.x;
        let dy = p_end.y - p_start.y;
        let dist = ((dx * dx + dy * dy) as f64).sqrt();
        if dist < 1.0 {
            return 0;
        }

        let steps = dist.ceil() as i32;
        let x_step = dx as f64 / steps as f64;
        let y_step = dy as f64 / steps as f64;
        let mut jumps = 0;
        let mut prev_color = -1;

        for i in 0..=steps {
            let x = p_start.x as f64 + i as f64 * x_step;
            let y = p_start.y as f64 + i as f64 * y_step;
            if let Some(val) = self
                .image
                .get_pixel_value(x.round() as usize, y.round() as usize, 0)
            {
                let color = if val < 128 { 0 } else { 1 };
                if prev_color != -1 && color != prev_color {
                    jumps += 1;
                }
                prev_color = color;
            }
        }
        jumps
    }

    fn find_corner_and_legs(
        &self,
        p1: crate::decode::region::PointFlow,
        p2: crate::decode::region::PointFlow,
    ) -> (
        Option<crate::decode::region::PointFlow>,
        crate::decode::region::PointFlow,
        crate::decode::region::PointFlow,
    ) {
        if let Some(leg) = self.trace_perpendicular(p1, p2) {
            return (Some(p1), p2, leg);
        }
        if let Some(leg) = self.trace_perpendicular(p2, p1) {
            return (Some(p2), p1, leg);
        }
        (None, p1, p2)
    }

    fn trace_perpendicular(
        &self,
        corner: crate::decode::region::PointFlow,
        other_end: crate::decode::region::PointFlow,
    ) -> Option<crate::decode::region::PointFlow> {
        let dx_in = other_end.loc.x - corner.loc.x;
        let dy_in = other_end.loc.y - corner.loc.y;
        let mut best_leg: Option<crate::decode::region::PointFlow> = None;
        let mut max_dist = 0;

        for dir in 0..8 {
            let mut probe = corner;
            probe.depart = dir;
            let next = crate::decode::region::find_strongest_neighbor(&self.image, probe, 1);
            if next.mag > 50 {
                let end = crate::decode::region::trail_blaze(&self.image, next, 1000, 1);
                let dx_out = end.loc.x - corner.loc.x;
                let dy_out = end.loc.y - corner.loc.y;
                let dist_sq = dx_out * dx_out + dy_out * dy_out;
                if dist_sq < 64 {
                    continue;
                }
                let len_in = ((dx_in * dx_in + dy_in * dy_in) as f64).sqrt();
                let len_out = ((dx_out * dx_out + dy_out * dy_out) as f64).sqrt();
                if len_in < 1.0 || len_out < 1.0 {
                    continue;
                }
                let dot = (dx_in * dx_out + dy_in * dy_out) as f64;
                let cos_theta = dot / (len_in * len_out);
                if cos_theta.abs() < 0.8 {
                    if dist_sq > max_dist {
                        max_dist = dist_sq;
                        best_leg = Some(end);
                    }
                }
            }
        }
        best_leg
    }

    pub fn populate_array(&self, region: &mut Region, msg: &mut Message, flip_y: bool) {
        for r in 0..region.mapping_rows {
            for c in 0..region.mapping_cols {
                let data_region_rows = region.size_idx.data_region_rows();
                let data_region_cols = region.size_idx.data_region_cols();
                let region_row = r / data_region_rows;
                let region_col = c / data_region_cols;
                let symbol_row = r + 1 + (2 * region_row);
                let symbol_col = c + 1 + (2 * region_col);
                let color = self.read_module_color(region, symbol_row, symbol_col);
                let is_on = color < 128;
                if is_on {
                    let array_r = if flip_y {
                        region.mapping_rows - 1 - r
                    } else {
                        r
                    };
                    let idx = (array_r * region.mapping_cols + c) as usize;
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

    pub fn decode_matrix_region(&self, region: &mut Region) -> Option<Message> {
        let mut candidates = Vec::new();
        let mut sizes_to_try = vec![
            region.size_idx,
            crate::types::SymbolSize::Square10,
            crate::types::SymbolSize::Square12,
            crate::types::SymbolSize::Square14,
            crate::types::SymbolSize::Square16,
            crate::types::SymbolSize::Square18,
            crate::types::SymbolSize::Square20,
            crate::types::SymbolSize::Square22,
            crate::types::SymbolSize::Square24,
            crate::types::SymbolSize::Rect8x18,
            crate::types::SymbolSize::Rect8x32,
            crate::types::SymbolSize::Rect12x26,
        ];
        sizes_to_try.sort_by_key(|a| std::cmp::Reverse(*a as i32));
        sizes_to_try.dedup();

        let p00 = region.corners[0];
        let p10 = region.corners[1];
        let p11 = region.corners[2];
        let p01 = region.corners[3];

        for size in sizes_to_try {
            region.size_idx = size;
            region.symbol_rows = size.symbol_rows();
            region.symbol_cols = size.symbol_cols();
            region.mapping_rows = size.data_region_rows() * size.vert_data_regions();
            region.mapping_cols = size.data_region_cols() * size.horiz_data_regions();

            region.update_corners(p00, p10, p01, p11);
            if let Some(msg) = self.try_decode(region, false) {
                candidates.push(msg);
            }
            if let Some(msg) = self.try_decode(region, true) {
                candidates.push(msg);
            }

            region.update_corners(p00, p01, p10, p11);
            if let Some(msg) = self.try_decode(region, false) {
                candidates.push(msg);
            }
            if let Some(msg) = self.try_decode(region, true) {
                candidates.push(msg);
            }
        }

        candidates.sort_by_key(|msg| {
            let printables = msg.output.iter().filter(|&&b| b >= 32 && b < 127).count();
            printables
        });
        candidates.pop()
    }

    fn try_decode(&self, region: &mut Region, flip_y: bool) -> Option<Message> {
        let mut msg = Message::new(region.size_idx, 0);
        self.populate_array(region, &mut msg, flip_y);
        crate::encode::placement::extract_codewords(&mut msg, region.size_idx);
        if crate::reedsol::ReedSolomon::decode(&mut msg.code, region.size_idx).is_ok() {
            if crate::decode::scheme::decode_data_stream(&mut msg, region.size_idx, 0).is_ok() {
                return Some(msg);
            }
        }
        None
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
        let text = b"ABC";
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
        img.data.fill(255);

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
                    let px_x = margin + c * module_size + 1;
                    let px_y = margin + r * module_size + 1;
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
        decoder.populate_array(&mut region, &mut msg_dec, false);

        for i in 0..msg_enc.array.len() {
            let enc_on = (msg_enc.array[i] & crate::types::MODULE_ON_RGB) != 0;
            let dec_on = (msg_dec.array[i] & crate::types::MODULE_ON_RGB) != 0;
            assert_eq!(enc_on, dec_on, "Module mismatch at index {}", i);
        }
    }

    #[test]
    fn test_detect_simple() {
        let width = 20;
        let height = 20;
        let mut img = Image::new(width, height, ImagePacking::K8bpp);
        img.data.fill(255);
        for y in 5..15 {
            img.set_pixel_value(5, y, 0, 0).unwrap();
        }
        for x in 5..15 {
            img.set_pixel_value(x, 5, 0, 0).unwrap();
        }
        let mut decoder = Decoder::new(img);
        let reg = decoder.get_next_region(None);
        assert!(reg.is_some(), "Failed to detect L-pattern");
    }
}
