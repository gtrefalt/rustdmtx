use crate::geometry::{Matrix3, Vector2};
use crate::image::Image;
use crate::types::SymbolSize;

#[derive(Debug, Clone, Copy)]
pub struct PixelLoc {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct PointFlow {
    pub plane: usize,
    pub arrive: i32, // 0-7 or -1 (None)
    pub depart: i32, // 0-7
    pub mag: i32,
    pub loc: PixelLoc,
}

impl Default for PointFlow {
    fn default() -> Self {
        Self {
            plane: 0,
            arrive: -1,
            depart: 0,
            mag: 0,
            loc: PixelLoc { x: 0, y: 0 },
        }
    }
}

// Direction vectors for 8 neighbors
const PATTERN_X: [i32; 8] = [-1, 0, 1, 1, 1, 0, -1, -1];
const PATTERN_Y: [i32; 8] = [-1, -1, -1, 0, 1, 1, 1, 0];

// Convolution coefficients for compass direction
const COEFFICIENT: [i32; 8] = [0, 1, 2, 1, 0, -1, -2, -1];

#[derive(Debug)]
pub struct Region {
    pub size_idx: SymbolSize,
    pub symbol_rows: i32,
    pub symbol_cols: i32,
    pub mapping_rows: i32,
    pub mapping_cols: i32,

    // Transform
    pub raw2fit: Matrix3,
    pub fit2raw: Matrix3,
    pub corners: [PixelLoc; 4],
}

impl Region {
    pub fn new(
        size_idx: SymbolSize,
        _p00: Vector2,
        _p10: Vector2,
        _p11: Vector2,
        _p01: Vector2,
    ) -> Option<Self> {
        let symbol_rows = size_idx.symbol_rows();
        let symbol_cols = size_idx.symbol_cols();
        let mapping_rows = size_idx.data_region_rows() * size_idx.vert_data_regions();
        let mapping_cols = size_idx.data_region_cols() * size_idx.horiz_data_regions();

        let raw2fit = Matrix3::identity(); // Placeholder
        let fit2raw = Matrix3::identity(); // Placeholder
        let corners = [PixelLoc { x: 0, y: 0 }; 4];

        Some(Self {
            size_idx,
            symbol_rows,
            symbol_cols,
            mapping_rows,
            mapping_cols,
            raw2fit,
            fit2raw,
            corners,
        })
    }
    pub fn update_corners(
        &mut self,
        p00: PixelLoc,
        p10: PixelLoc,
        p01: PixelLoc,
        p11: PixelLoc,
    ) -> bool {
        self.corners[0] = p00;
        self.corners[1] = p10;
        self.corners[2] = p11;
        self.corners[3] = p01;

        // Re-calculate fit2raw based on these corners
        let v00 = Vector2::new(self.corners[0].x as f64, self.corners[0].y as f64);
        let v10 = Vector2::new(self.corners[1].x as f64, self.corners[1].y as f64);
        let v11 = Vector2::new(self.corners[2].x as f64, self.corners[2].y as f64);
        let v01 = Vector2::new(self.corners[3].x as f64, self.corners[3].y as f64);

        let src_p00 = Vector2::new(0.0, 0.0);
        let src_p10 = Vector2::new(1.0, 0.0);
        let src_p11 = Vector2::new(1.0, 1.0);
        let src_p01 = Vector2::new(0.0, 1.0);

        self.fit2raw = Matrix3::fit(v00, v10, v11, v01, src_p00, src_p10, src_p11, src_p01);

        // TODO: Calculate raw2fit (inverse) if needed
        true
    }
}

pub fn trail_blaze(image: &Image, flow_start: PointFlow, max_steps: i32, sign: i32) -> PointFlow {
    let mut flow = flow_start;
    for _ in 0..max_steps {
        let next = find_strongest_neighbor(image, flow, sign);
        if next.mag == 0 {
            break;
        }
        flow = next;
    }
    flow
}

pub fn seek_edge(image: &Image, loc: PixelLoc, _edge_thresh: i32) -> Option<PointFlow> {
    let _channel_count = image.pixel_packing as i32; // This is enum, logic differs.
                                                     // In libdmtx it iterates channels. For RGB24, 3 channels.
    let channels = 3; // Assume RGB for now

    let mut best_flow = PointFlow::default();
    let mut best_mag = 0;

    for i in 0..channels {
        if let Some(flow) = get_point_flow(image, i, loc, -1) {
            if i == 0 || flow.mag > best_mag {
                best_flow = flow;
                best_mag = flow.mag;
            }
        }
    }

    if best_mag < 10 {
        // Hardcoded 10 in C
        return None;
    }

    let flow = best_flow;

    // Check neighbors to confirm edge
    let flow_pos = find_strongest_neighbor(image, flow, 1);
    let flow_neg = find_strongest_neighbor(image, flow, -1);

    if flow_pos.mag != 0 && flow_neg.mag != 0 {
        let flow_pos_back = find_strongest_neighbor(image, flow_pos, -1);
        let flow_neg_back = find_strongest_neighbor(image, flow_neg, 1);

        if flow_pos.arrive == (flow_pos_back.arrive + 4) % 8
            && flow_neg.arrive == (flow_neg_back.arrive + 4) % 8
        {
            let mut res = flow;
            res.arrive = -1; // dmtxNeighborNone
            return Some(res);
        }
    }

    None
}

fn get_point_flow(image: &Image, channel: usize, loc: PixelLoc, arrive: i32) -> Option<PointFlow> {
    let mut mag = [0i32; 4];
    let mut color_pattern = [0i32; 8];

    // Read 8 neighbors
    for i in 0..8 {
        let x_adj = loc.x + PATTERN_X[i];
        let y_adj = loc.y + PATTERN_Y[i];

        // Bounds check handled by get_pixel_value
        // C code returns if fail.
        let val = image.get_pixel_value(x_adj as usize, y_adj as usize, channel)?;
        color_pattern[i] = val as i32;
    }

    let mut compass_max = 0;
    let mut _max_val = 0;

    for compass in 0..4 {
        for pattern_idx in 0..8 {
            let coeff_idx = (pattern_idx as i32 - compass as i32 + 8) % 8;
            let coeff = COEFFICIENT[coeff_idx as usize];
            if coeff == 0 {
                continue;
            }

            let color = color_pattern[pattern_idx];
            match coeff {
                2 => mag[compass] += color,
                1 => mag[compass] += color,
                -2 => mag[compass] -= color,
                -1 => mag[compass] -= color,
                _ => {}
            }
        }

        if compass != 0 && mag[compass].abs() > mag[compass_max].abs() {
            compass_max = compass;
        }
    }

    let magnitude = mag[compass_max].abs();
    let depart = if mag[compass_max] > 0 {
        compass_max + 4
    } else {
        compass_max
    };

    Some(PointFlow {
        plane: channel,
        arrive,
        depart: depart as i32,
        mag: magnitude,
        loc,
    })
}

pub fn find_strongest_neighbor(image: &Image, center: PointFlow, sign: i32) -> PointFlow {
    let attempt = if sign < 0 {
        center.depart
    } else {
        (center.depart + 4) % 8
    };

    let mut strong_idx = -1;
    let mut strong_flow = PointFlow::default();

    // In C, it checks occupied cache here. We don't have cache access in this pure function.
    // We assume caller handles cache or we ignore it for "strongest neighbor" calculation purely on image data.
    // The C code uses `cache` to check `0x80`.

    for i in 0..8 {
        let loc = PixelLoc {
            x: center.loc.x + PATTERN_X[i],
            y: center.loc.y + PATTERN_Y[i],
        };

        // Diff check
        let mut attempt_diff = (attempt - i as i32).abs();
        if attempt_diff > 4 {
            attempt_diff = 8 - attempt_diff;
        }
        if attempt_diff > 1 {
            continue;
        }

        if let Some(flow) = get_point_flow(image, center.plane, loc, i as i32) {
            if strong_idx == -1
                || flow.mag > strong_flow.mag
                || (flow.mag == strong_flow.mag && (i & 1) != 0)
            {
                strong_idx = i as i32;
                strong_flow = flow;
            }
        }
    }

    strong_flow
}
