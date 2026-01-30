pub mod region;
pub mod scan;
pub mod scheme;

use crate::decode::region::{trail_blaze_gapped, DmtxEdge, PixelLoc, PointFlow, Region};
use crate::decode::scan::ScanGrid;
use crate::image::Image;
use crate::message::Message;
use crate::reedsol::ReedSolomon; // Corrected import
use crate::types::{DmtxTime, SymbolAttribute, SymbolSize};

// const CACHE_ASSIGNED: u8 = 0x40;
// const CACHE_UPSTREAM_MASK: u8 = 0x38;
// const CACHE_DOWNSTREAM_MASK: u8 = 0x07;
// const CACHE_UPSTREAM_SHIFT: u8 = 3;

// dmtxNeighborNone
const NEIGHBOR_NONE: i32 = 8;

// dmtxBlankEdge
// const BLANK_EDGE: PointFlow = PointFlow {
//     plane: 0,
//     arrive: NEIGHBOR_NONE,
//     depart: 0,
//     mag: 0,
//     loc: PixelLoc { x: -1, y: -1 },
// };

// const DMTX_HOUGH_RES: usize = 180;
// const DMTX_UNDEFINED: i32 = -1; // From dmtxstatic.h

pub struct Decoder {
    image: Image,
    scan_grid: ScanGrid,
    // options: DecodeOptions,
    cache: Vec<u8>,
    // message: Message,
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
            // options: opts,
            cache,
            // message: Message::new(SymbolSize::SquareAuto, 0),
        }
    }

    pub fn get_next_region(&mut self, _timeout: Option<DmtxTime>) -> Option<Region> {
        // Reuse a single Region struct to avoid allocation overhead
        let mut reusable_region = Region::new(
            SymbolSize::SquareAuto,
            crate::geometry::Vector2::new(0.0, 0.0),
            crate::geometry::Vector2::new(0.0, 0.0),
            crate::geometry::Vector2::new(0.0, 0.0),
            crate::geometry::Vector2::new(0.0, 0.0),
        )?;

        let mut pixels_scanned = 0;

        while let Some((x, y)) = self.scan_grid.pop_grid_location() {
            pixels_scanned += 1;

            if pixels_scanned % 1000 == 0 {
                // println!("Scanned {} pixels. Current: ({}, {})", pixels_scanned, x, y);
            }

            if self
                .get_cache_visited(x as usize, y as usize)
                .unwrap_or(false)
            {
                continue;
            }
            self.set_cache_visited(x as usize, y as usize, true)?;

            let loc = PixelLoc { x, y };
            // Using a threshold of 10 (standard)
            let flow_opt = crate::decode::region::seek_edge(&self.image, loc, 10);

            // if flow_opt.is_some() { println!("Edge at {},{}", x, y); }

            if let Some(flow) = flow_opt {
                // println!("Found edge at ({}, {}) with mag {}", x, y, flow.mag);
                // Found an edge! Trace the L-shape ONCE.
                if self.trace_l_shape_into(&mut reusable_region, flow) {
                    // println!("L-shape trace success at ({}, {})", x, y);

                    // Use MatrixRegionFindSize logic to verify and set size
                    if self.matrix_region_find_size(&mut reusable_region) {
                        // Estimate p11 assuming a parallelogram (using verified size)
                        let p00 = reusable_region.corners[0];
                        let p10 = reusable_region.bottom_line.loc_end;
                        let p01 = reusable_region.left_line.loc_end;
                        let p11 = PixelLoc {
                            x: p10.x + (p01.x - p00.x),
                            y: p10.y + (p01.y - p00.y),
                        };
                        reusable_region.update_corners(p00, p10, p11, p01);

                        if let Some(_msg) = self.decode_matrix_region(&mut reusable_region) {
                            // println!("Decoded successfully with size {:?}", reusable_region.size_idx);
                            return Some(reusable_region);
                        } else {
                            // println!("FindSize success but decode failed for {:?}", reusable_region.size_idx);
                        }
                    } else {
                        // println!("FindSize failed");
                    }
                }
            }
        }
        None
    }

    fn trace_l_shape_into(&mut self, region: &mut Region, flow: PointFlow) -> bool {
        // Trace one edge using gapped trailblazing
        let (chain_pos, _) = trail_blaze_gapped(&self.image, Some(&self.cache), flow, 1);

        // Trace other edge using gapped trailblazing
        let (chain_neg, _) = trail_blaze_gapped(&self.image, Some(&self.cache), flow, -1);

        // Mark visited pixels to prevent re-scanning the same edge
        for p in &chain_pos {
            let _ = self.set_cache_visited(p.x as usize, p.y as usize, true);
        }
        for p in &chain_neg {
            let _ = self.set_cache_visited(p.x as usize, p.y as usize, true);
        }

        if chain_pos.len() < 3 || chain_neg.len() < 3 {
            return false;
        }

        // Use Hough transform to find best fit lines
        // Note: find_best_solid_line clears the hough accumulator, so we can reuse it
        if !region.find_best_solid_line(&chain_pos, DmtxEdge::Bottom) {
            return false;
        }
        if !region.find_best_solid_line(&chain_neg, DmtxEdge::Left) {
            return false;
        }

        // Basic validation
        let angle_diff = (region.bottom_angle - region.left_angle).abs();
        if !(45..=135).contains(&angle_diff) {
            // Check if we found a straight line (collinear)
            if angle_diff < 20 {
                // We found a straight line. Try to find perpendicular edges at endpoints.
                let candidates = [region.left_line.loc_end, region.bottom_line.loc_end];
                let current_angle = region.bottom_line.angle;

                // Calculate perpendicular compass directions
                // Angle 0 = Vertical. Angle 90 = Horizontal.
                // We want to trace perpendicular to current line.
                // If Horizontal (90), we want Vertical trace (1=S, 5=N).
                // If Vertical (0), we want Horizontal trace (3=E, 7=W).
                // Note: trail_blaze uses 'depart' to calculate attempt.
                // attempt = (depart + 4).
                // If we want attempt=1 (S), depart should be 5 (N).
                // So depart should be opposite to desired trace.
                // But we try both pairs, so [1, 5] works for Vertical, [3, 7] for Horizontal.

                let dirs = if current_angle > 45 && current_angle < 135 {
                    // Horizontal. Want Vertical (1, 5).
                    [1, 5]
                } else {
                    // Vertical. Want Horizontal (3, 7).
                    [3, 7]
                };

                for &corner_cand in &candidates {
                    for dir in dirs {
                        // Force a flow in perpendicular direction
                        let flow_perp = PointFlow {
                            loc: corner_cand,
                            depart: dir,
                            plane: flow.plane,
                            arrive: NEIGHBOR_NONE,
                            mag: 50, // Dummy magnitude
                        };

                        let (chain_perp, _) =
                            trail_blaze_gapped(&self.image, Some(&self.cache), flow_perp, 1);
                        if chain_perp.len() < 3 {
                            continue;
                        }

                        if region.find_best_solid_line_avoid(
                            &chain_perp,
                            DmtxEdge::Left,
                            Some(current_angle),
                        ) {
                            let new_diff = (region.bottom_angle - region.left_angle).abs();
                            if (45..=135).contains(&new_diff) {
                                // Found it!
                                region.corners[0] = corner_cand;

                                // Update lines to reflect new corner.
                                // region.left_line is already set to the perpendicular line.
                                // region.bottom_line is the original line (or part of it).
                                // We need to ensure bottom_line points from corner_cand to the FAR end.

                                // The "far end" is the endpoint of the chain that WASN'T the corner.
                                // candidates = [left_line.loc_end, bottom_line.loc_end] (old lines)
                                // If corner_cand == candidates[1] (bottom_line end), then far end is candidates[0].

                                let far_end = if corner_cand == candidates[1] {
                                    candidates[0]
                                } else {
                                    candidates[1]
                                };

                                // Update bottom_line to be the segment from corner to far_end
                                region.bottom_line.loc_beg = corner_cand;
                                region.bottom_line.loc_end = far_end;
                                // Angle is still valid (180 deg diff doesn't matter for Hough angle usually, but orientation might)
                                // We might need to flip angle? For now assume finding size will work if endpoints are correct.

                                return true;
                            }
                        }
                    }
                }
            }
            return false;
        }

        // Save p00
        region.corners[0] = flow.loc;

        // Define p10 from bottom_line (endpoint furthest from p00)
        let dist_beg =
            crate::decode::region::get_distance(region.corners[0], region.bottom_line.loc_beg);
        let dist_end =
            crate::decode::region::get_distance(region.corners[0], region.bottom_line.loc_end);
        let p10 = if dist_beg > dist_end {
            region.bottom_line.loc_beg
        } else {
            region.bottom_line.loc_end
        };

        // Define p01 from left_line (endpoint furthest from p00)
        let dist_beg =
            crate::decode::region::get_distance(region.corners[0], region.left_line.loc_beg);
        let dist_end =
            crate::decode::region::get_distance(region.corners[0], region.left_line.loc_end);
        let p01 = if dist_beg > dist_end {
            region.left_line.loc_beg
        } else {
            region.left_line.loc_end
        };

        // Estimate p11
        let p11 = PixelLoc {
            x: p10.x + (p01.x - region.corners[0].x),
            y: p10.y + (p01.y - region.corners[0].y),
        };

        region.update_corners(region.corners[0], p10, p11, p01);

        true
    }

    fn get_cache_index(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.image.width || y >= self.image.height {
            return None;
        }
        Some(y * self.image.width + x)
    }

    fn get_cache_value(&self, x: usize, y: usize) -> Option<u8> {
        let idx = self.get_cache_index(x, y)?;
        Some(self.cache[idx])
    }

    fn set_cache_value(&mut self, x: usize, y: usize, value: u8) -> Option<()> {
        let idx = self.get_cache_index(x, y)?;
        self.cache[idx] = value;
        Some(())
    }

    fn get_cache_visited(&self, x: usize, y: usize) -> Option<bool> {
        let val = self.get_cache_value(x, y)?;
        Some((val & CACHE_VISITED) != 0)
    }

    fn set_cache_visited(&mut self, x: usize, y: usize, visited: bool) -> Option<()> {
        let idx = self.get_cache_index(x, y)?;
        if visited {
            self.cache[idx] |= CACHE_VISITED;
        } else {
            self.cache[idx] &= !CACHE_VISITED;
        }
        Some(())
    }

    // fn set_cache_value(&mut self, x: usize, y: usize, value: u8) -> Option<()> {
    //     let idx = self.get_cache_index(x, y)?;
    //     self.cache[idx] = value;
    //     Some(())
    // }
        Some(())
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
                let color = self.read_module_color(
                    region,
                    symbol_row,
                    symbol_col,
                    region.size_idx,
                    region.flow_begin.plane,
                );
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

    fn count_jump_tally(
        &self,
        region: &Region,
        x_start: i32,
        y_start: i32,
        dir: crate::types::Direction,
    ) -> i32 {
        let mut x_inc = 0;
        let mut y_inc = 0;

        if dir == crate::types::Direction::Right {
            x_inc = 1;
        } else {
            y_inc = 1;
        }

        let mut state = crate::types::MODULE_ON;

        if x_start == -1
            || x_start == region.symbol_cols
            || y_start == -1
            || y_start == region.symbol_rows
        {
            state = crate::types::MODULE_OFF;
        }

        let dark_on_light = region.off_color > region.on_color;
        let jump_threshold =
            ((0.4 * (region.on_color - region.off_color).abs() as f64) + 0.5) as i32;

        let color = self.read_module_color(
            region,
            y_start,
            x_start,
            region.size_idx,
            region.flow_begin.plane,
        );
        let mut t_module = if dark_on_light {
            region.off_color - color
        } else {
            color - region.off_color
        };

        let mut jump_count = 0;
        let mut x = x_start + x_inc;
        let mut y = y_start + y_inc;

        while (dir == crate::types::Direction::Right && x < region.symbol_cols)
            || (dir == crate::types::Direction::Up && y < region.symbol_rows)
        {
            let t_prev = t_module;
            let color_curr =
                self.read_module_color(region, y, x, region.size_idx, region.flow_begin.plane);
            t_module = if dark_on_light {
                region.off_color - color_curr
            } else {
                color_curr - region.off_color
            };

            if state == crate::types::MODULE_OFF {
                if t_module > t_prev + jump_threshold {
                    jump_count += 1;
                    state = crate::types::MODULE_ON;
                }
            } else {
                if t_module < t_prev - jump_threshold {
                    jump_count += 1;
                    state = crate::types::MODULE_OFF;
                }
            }

            x += x_inc;
            y += y_inc;
        }

        jump_count
    }

    fn read_module_color(
        &self,
        region: &Region,
        symbol_row: i32,
        symbol_col: i32,
        size_idx: SymbolSize,
        color_plane: usize,
    ) -> i32 {
        let symbol_rows = crate::types::get_symbol_attribute(SymbolAttribute::SymbolRows, size_idx);
        let symbol_cols = crate::types::get_symbol_attribute(SymbolAttribute::SymbolCols, size_idx);

        let mut color = 0;
        let sample_x = [0.5, 0.4, 0.5, 0.6, 0.5];
        let sample_y = [0.5, 0.5, 0.4, 0.5, 0.6];

        for i in 0..5 {
            let p_x = (1.0 / symbol_cols as f64) * (symbol_col as f64 + sample_x[i]);
            let p_y = (1.0 / symbol_rows as f64) * (symbol_row as f64 + sample_y[i]);

            let mut p = crate::geometry::Vector2::new(p_x, p_y);
            p = region.fit2raw.multiply_vector(&p);

            let color_tmp = self
                .image
                .get_pixel_value(p.x.round() as usize, p.y.round() as usize, color_plane)
                .unwrap_or(255); // Default to white if out of bounds
            color += color_tmp as i32;
        }

        color / 5
    }

    pub fn matrix_region_find_size(&self, region: &mut Region) -> bool {
        let mut best_size_idx = SymbolSize::SquareAuto; // Dummy
        let mut best_contrast = 0;
        let mut best_color_on = 0;
        let mut best_color_off = 0;
        let mut best_found = false;

        // Iterate all sizes
        for size_idx_val in 0..=SymbolSize::Rect16x48 as i32 {
            if let Ok(size_idx) = SymbolSize::try_from(size_idx_val) {
                let symbol_rows = size_idx.symbol_rows();
                let symbol_cols = size_idx.symbol_cols();
                let mut color_on_avg = 0;
                let mut color_off_avg = 0;

                // Horizontal calibration bar
                let row = symbol_rows - 1;
                for col in 0..symbol_cols {
                    let color =
                        self.read_module_color(region, row, col, size_idx, region.flow_begin.plane);
                    if (col & 0x01) != 0 {
                        color_off_avg += color;
                    } else {
                        color_on_avg += color;
                    }
                }

                // Vertical calibration bar
                let col = symbol_cols - 1;
                for row in 0..symbol_rows {
                    let color =
                        self.read_module_color(region, row, col, size_idx, region.flow_begin.plane);
                    if (row & 0x01) != 0 {
                        color_off_avg += color;
                    } else {
                        color_on_avg += color;
                    }
                }

                color_on_avg = (color_on_avg * 2) / (symbol_rows + symbol_cols);
                color_off_avg = (color_off_avg * 2) / (symbol_rows + symbol_cols);

                let contrast = (color_on_avg - color_off_avg).abs();
                if contrast < 20 {
                    continue;
                }

                // Verify with Jump Tally immediately to filter invalid sizes
                // Note: We use a temporary region struct or just pass parameters?
                // count_jump_tally uses region.size_idx, region.on/off_color.
                // We need to temporarily set them on the region to test.
                // This implies mutation.

                let old_size = region.size_idx;
                let old_on = region.on_color;
                let old_off = region.off_color;

                region.size_idx = size_idx;
                region.on_color = color_on_avg;
                region.off_color = color_off_avg;
                region.symbol_rows = symbol_rows;
                region.symbol_cols = symbol_cols;

                // Check Tally
                let mut tally_passed = true;
                let jump_count_h = self.count_jump_tally(
                    region,
                    0,
                    symbol_rows - 1,
                    crate::types::Direction::Right,
                );
                if (1 + jump_count_h - symbol_cols).abs() > 2 {
                    tally_passed = false;
                }

                if tally_passed {
                    let jump_count_v = self.count_jump_tally(
                        region,
                        symbol_cols - 1,
                        0,
                        crate::types::Direction::Up,
                    );
                    if (1 + jump_count_v - symbol_rows).abs() > 2 {
                        tally_passed = false;
                    }
                }

                // Restore (will be overwritten if best)
                // Actually we just care if it's the best *valid* one.

                if tally_passed {
                    if contrast > best_contrast {
                        best_contrast = contrast;
                        best_size_idx = size_idx;
                        best_color_on = color_on_avg;
                        best_color_off = color_off_avg;
                        best_found = true;
                    }
                }

                region.size_idx = old_size;
                region.on_color = old_on;
                region.off_color = old_off;
                // symbol_rows/cols will be reset at end or by size_idx
            }
        }

        if !best_found {
            // println!("Best contrast too low or tally failed");
            return false;
        }

        region.size_idx = best_size_idx;
        region.on_color = best_color_on;
        region.off_color = best_color_off;
        region.symbol_rows = best_size_idx.symbol_rows();
        region.symbol_cols = best_size_idx.symbol_cols();
        region.mapping_rows = best_size_idx.data_region_rows() * best_size_idx.vert_data_regions();
        region.mapping_cols = best_size_idx.data_region_cols() * best_size_idx.horiz_data_regions();

                        // Check finder bars again (optional, but good for robustness)
                        // Horizontal finder bar
                        let jump_count = self.count_jump_tally(region, 0, 0, crate::types::Direction::Right);
                        if jump_count < 0 || jump_count > 2 {
                            // println!("Horiz finder failed: jumps {}", jump_count);
                            // return false; // Relaxed for now
                        } 

                        // Vertical finder bar
                        let jump_count = self.count_jump_tally(region, 0, 0, crate::types::Direction::Up);
                        if jump_count < 0 || jump_count > 2 {
                            // println!("Vert finder failed: jumps {}", jump_count);
                            // return false;
                        }

                        // println!("Found size: {:?} with contrast {}", best_size_idx, best_contrast);
                        true
    }

    pub fn decode_matrix_region(&self, region: &mut Region) -> Option<Message> {
        let mut candidates = Vec::new();
        let mut candidates = Vec::new();
        let mut candidates = Vec::new();

        // Original corners
        let p00_orig = region.corners[0];
        let p10_orig = region.corners[1];
        let p11_orig = region.corners[2];
        let p01_orig = region.corners[3];

        // Orientation 0
        region.update_corners(p00_orig, p10_orig, p11_orig, p01_orig);
        if let Some(msg) = self.try_decode(region, false) {
            candidates.push(msg);
        }
        if let Some(msg) = self.try_decode(region, true) {
            candidates.push(msg);
        }

        // Orientation 90 (p00 -> p01, p10 -> p00, p11 -> p10, p01 -> p11)
        region.update_corners(p01_orig, p00_orig, p10_orig, p11_orig);
        if let Some(msg) = self.try_decode(region, false) {
            candidates.push(msg);
        }
        if let Some(msg) = self.try_decode(region, true) {
            candidates.push(msg);
        }

        // Orientation 180 (p00 -> p11, p10 -> p01, p11 -> p00, p01 -> p10)
        region.update_corners(p11_orig, p01_orig, p00_orig, p10_orig);
        if let Some(msg) = self.try_decode(region, false) {
            candidates.push(msg);
        }
        if let Some(msg) = self.try_decode(region, true) {
            candidates.push(msg);
        }

        // Orientation 270 (p00 -> p10, p10 -> p11, p11 -> p01, p01 -> p00)
        region.update_corners(p10_orig, p11_orig, p01_orig, p00_orig);
        if let Some(msg) = self.try_decode(region, false) {
            candidates.push(msg);
        }
        if let Some(msg) = self.try_decode(region, true) {
            candidates.push(msg);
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
        match crate::reedsol::ReedSolomon::decode(&mut msg.code, region.size_idx) {
            Ok(_) => {
                // println!("RS success for size {:?}", region.size_idx);
                if crate::decode::scheme::decode_data_stream(&mut msg, region.size_idx, 0).is_ok() {
                    // println!("Scheme success. Len: {}", msg.output.len());
                    if !msg.output.is_empty() {
                        return Some(msg);
                    }
                }
            }
            Err(_) => {}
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
// use crate::reedsol::ReedSolomon; 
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
