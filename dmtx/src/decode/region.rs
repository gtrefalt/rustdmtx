use crate::geometry::{Matrix3, Vector2};
use crate::image::Image;
use crate::types::SymbolSize;

// const HOUGH_SKIP_BIG: i32 = 20;
// const HOUGH_SKIP_SMALL: i32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DmtxEdge {
    None,
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PixelLoc {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct Follow {
    pub loc: PixelLoc,
    pub step: i32,
    pub neighbor: u8, // This will be the cached u8 value
}

impl Default for Follow {
    fn default() -> Self {
        Self {
            loc: PixelLoc::default(),
            step: 0,
            neighbor: 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PointFlow {
    pub plane: usize,
    pub arrive: i32, // 0-7 or -1 (None)
    pub depart: i32, // 0-7
    pub mag: i32,
    pub loc: PixelLoc,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Ray2 {
    pub p: Vector2,
    pub v: Vector2,
    pub t_min: f64,
    pub t_max: f64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BresLine {
    pub x_step: i32,
    pub y_step: i32,
    pub x_delta: i32,
    pub y_delta: i32,
    pub steep: i32,
    pub x_out: i32,
    pub y_out: i32,
    pub travel: i32,
    pub outward: i32,
    pub error: i32,
    pub loc: PixelLoc,
    pub loc0: PixelLoc,
    pub loc1: PixelLoc,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct BestLine {
    pub angle: i32,
    pub h_offset: i32,
    pub mag: i32,
    pub devn: i32,
    pub dist_sq: i32,

    pub loc_beg: PixelLoc,
    pub loc_end: PixelLoc,
    pub loc_pos: PixelLoc,
    pub loc_neg: PixelLoc,

    pub step_beg: i32,
    pub step_pos: i32,
    pub step_neg: i32,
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
pub const PATTERN_X: [i32; 8] = [-1, 0, 1, 1, 1, 0, -1, -1];
pub const PATTERN_Y: [i32; 8] = [-1, -1, -1, 0, 1, 1, 1, 0];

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

    // Orientation
    pub flow_begin: PointFlow,
    pub final_pos: PixelLoc,
    pub final_neg: PixelLoc,
    pub jump_to_neg: i32,
    pub jump_to_pos: i32,
    pub steps_total: i32,
    pub bound_min: PixelLoc,
    pub bound_max: PixelLoc,

    pub polarity: i32,
    pub loc_r: PixelLoc,
    pub step_r: i32,
    pub loc_t: PixelLoc,
    pub step_t: i32,
    pub left_loc: PixelLoc,
    pub left_angle: i32,
    pub bottom_loc: PixelLoc,
    pub bottom_angle: i32,
    pub left_line: BestLine,
    pub bottom_line: BestLine,
    pub left_known: bool,
    pub bottom_known: bool,
    pub top_known: bool,
    pub right_known: bool,
    pub top_loc: PixelLoc,
    pub top_angle: i32,
    pub right_loc: PixelLoc,
    pub right_angle: i32,
    pub on_color: i32,
    pub off_color: i32,

    // Hough transform accumulators
    pub hough: Vec<Vec<i32>>,
    pub hough_devn: Vec<Vec<i32>>,
}

impl Region {
    pub fn find_best_solid_line(&mut self, chain: &[PixelLoc], line_num: DmtxEdge) -> bool {
        self.find_best_solid_line_avoid(chain, line_num, None)
    }

    pub fn find_best_solid_line_avoid(
        &mut self,
        chain: &[PixelLoc],
        line_num: DmtxEdge,
        avoid_angle: Option<i32>,
    ) -> bool {
        let line = match line_num {
            DmtxEdge::Left => &mut self.left_line,
            DmtxEdge::Bottom => &mut self.bottom_line,
            _ => return false,
        };

        let mut hough_scores = [0; 180];
        let p_start = chain[0];

        let mut hough_test = [false; 180];
        if let Some(avoid) = avoid_angle {
            let hough_min = (avoid + 180 / 6) % 180;
            let hough_max = (avoid - 180 / 6 + 180) % 180;
            for i in 0..180 {
                let i_i32 = i as i32;
                if hough_min > hough_max {
                    if i_i32 > hough_min || i_i32 < hough_max {
                        hough_test[i] = true;
                    }
                } else {
                    if i_i32 > hough_min && i_i32 < hough_max {
                        hough_test[i] = true;
                    }
                }
            }
        } else {
            hough_test.fill(true);
        }

        for point in chain {
            let x_diff = point.x - p_start.x;
            let y_diff = point.y - p_start.y;

            for angle in 0..180 {
                if !hough_test[angle] {
                    continue;
                }

                let dh = (RHV_X[angle] * y_diff) - (RHV_Y[angle] * x_diff);
                if dh.abs() < 384 {
                    hough_scores[angle] += 1;
                }
            }
        }

        // Part 2: Find best line
        let mut best_hough_mag = 0;
        let mut best_angle = -1;

        for angle in 0..180 {
            if !hough_test[angle] {
                continue;
            }

            if hough_scores[angle] > best_hough_mag {
                best_hough_mag = hough_scores[angle];
                best_angle = angle as i32;
            }
        }

        if best_hough_mag < 5 {
            return false;
        }

        // Part 4: Find travel limits and calculate distance
        let (loc_beg, loc_end) = find_travel_limits(chain, best_angle as f64);

        line.angle = best_angle;
        line.mag = best_hough_mag;
        line.loc_beg = loc_beg;
        line.loc_end = loc_end;

        if line_num == DmtxEdge::Left {
            self.left_angle = line.angle;
            self.left_loc = PixelLoc {
                x: (loc_beg.x + loc_end.x) / 2,
                y: (loc_beg.y + loc_end.y) / 2,
            };
            self.left_known = true;
        } else if line_num == DmtxEdge::Bottom {
            self.bottom_angle = line.angle;
            self.bottom_loc = PixelLoc {
                x: (loc_beg.x + loc_end.x) / 2,
                y: (loc_beg.y + loc_end.y) / 2,
            };
            self.bottom_known = true;
        }

        true
    }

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

        let hough = vec![vec![0; 400]; 180];
        let hough_devn = vec![vec![0; 400]; 180];

        Some(Self {
            size_idx,
            symbol_rows,
            symbol_cols,
            mapping_rows,
            mapping_cols,
            raw2fit,
            fit2raw,
            corners,
            flow_begin: PointFlow::default(),
            final_pos: PixelLoc::default(),
            final_neg: PixelLoc::default(),
            jump_to_neg: 0,
            jump_to_pos: 0,
            steps_total: 0,
            bound_min: PixelLoc::default(),
            bound_max: PixelLoc::default(),
            polarity: 0,
            loc_r: PixelLoc::default(),
            step_r: 0,
            loc_t: PixelLoc::default(),
            step_t: 0,
            left_loc: PixelLoc::default(),
            left_angle: 0,
            bottom_loc: PixelLoc::default(),
            bottom_angle: 0,
            left_line: BestLine::default(),
            bottom_line: BestLine::default(),
            left_known: false,
            bottom_known: false,
            top_known: false,
            right_known: false,
            top_loc: PixelLoc::default(),
            top_angle: 0,
            right_loc: PixelLoc::default(),
            right_angle: 0,
            on_color: 0,
            off_color: 0,
            hough,
            hough_devn,
        })
    }
    pub fn update_corners(
        &mut self,
        p00: PixelLoc,
        p10: PixelLoc,
        p11: PixelLoc,
        p01: PixelLoc,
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

fn find_travel_limits(chain: &[PixelLoc], angle: f64) -> (PixelLoc, PixelLoc) {
    let mut loc_beg = PixelLoc::default();
    let mut loc_end = PixelLoc::default();
    let mut travel_beg = f64::MAX;
    let mut travel_end = f64::MIN;

    // Angle is the line direction (Hough Angle 0 = Horizontal).
    // We want to project points onto the line vector (cos, sin).
    let rad = std::f64::consts::PI * angle / 180.0;
    let tan_x = rad.cos();
    let tan_y = rad.sin();

    for point in chain {
        let travel = point.x as f64 * tan_x + point.y as f64 * tan_y;

        if travel < travel_beg {
            travel_beg = travel;
            loc_beg = *point;
        }
        if travel > travel_end {
            travel_end = travel;
            loc_end = *point;
        }
    }

    (loc_beg, loc_end)
}

pub fn get_distance(p0: PixelLoc, p1: PixelLoc) -> i32 {
    let dx = p0.x - p1.x;
    let dy = p0.y - p1.y;
    (dx * dx + dy * dy) as i32
}

pub const CACHE_VISITED: u8 = 0x80;

pub fn trail_blaze_gapped(
    image: &Image,
    cache: Option<&[u8]>,
    flow_begin: PointFlow,
    sign: i32,
) -> (Vec<PixelLoc>, PointFlow) {
    let mut chain = Vec::with_capacity(4000);
    let mut flow = flow_begin;

    for _ in 0..4000 {
        let next_flow_res = find_strongest_neighbor_gapped(image, cache, flow, sign);

        match next_flow_res {
            Some(next_flow) => {
                // Check for sharp turn
                let mut dir_change = (next_flow.depart - flow.depart).abs();
                if dir_change > 4 {
                    dir_change = 8 - dir_change;
                }
                if dir_change > 1 {
                    // Turn > 45 degrees. Stop.
                    break;
                }

                chain.push(next_flow.loc);
                flow = next_flow;
            }
            None => {
                // Nothing found, try to jump gap
                let jump_x = flow.loc.x + sign * PATTERN_X[((flow.depart + 4) % 8) as usize];
                let jump_y = flow.loc.y + sign * PATTERN_Y[((flow.depart + 4) % 8) as usize];
                let jump_loc = PixelLoc {
                    x: jump_x,
                    y: jump_y,
                };

                if let Some(jump_flow) = get_point_flow(image, 0, jump_loc, -1) {
                    chain.push(jump_flow.loc);
                    flow = jump_flow;
                } else {
                    break; // Failed to jump gap
                }
            }
        }
    }

    (chain, flow)
}

// A version of find_strongest_neighbor that returns an Option
pub fn find_strongest_neighbor_gapped(
    image: &Image,
    cache: Option<&[u8]>,
    center: PointFlow,
    sign: i32,
) -> Option<PointFlow> {
    let attempt = if sign < 0 {
        center.depart
    } else {
        (center.depart + 4) % 8
    };

    let mut strong_idx = -1;
    let mut strong_flow = PointFlow::default();

    for i in 0..8 {
        let loc = PixelLoc {
            x: center.loc.x + PATTERN_X[i as usize],
            y: center.loc.y + PATTERN_Y[i as usize],
        };

        // Check cache
        if let Some(c) = cache {
            if loc.x >= 0 && loc.x < image.width as i32 && loc.y >= 0 && loc.y < image.height as i32
            {
                let idx = loc.y as usize * image.width + loc.x as usize;
                if (c[idx] & CACHE_VISITED) != 0 {
                    continue;
                }
            }
        }

        let mut attempt_diff = (attempt - i).abs();
        if attempt_diff > 4 {
            attempt_diff = 8 - attempt_diff;
        }
        if attempt_diff > 1 {
            continue;
        }

        if let Some(flow) = get_point_flow(image, center.plane, loc, i) {
            if strong_idx == -1
                || flow.mag > strong_flow.mag
                || (flow.mag == strong_flow.mag && (i & 1) != 0)
            {
                strong_idx = i;
                strong_flow = flow;
            }
        }
    }

    if strong_idx != -1 {
        Some(strong_flow)
    } else {
        None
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

    // Temporarily disabled neighbor check for debugging
    return Some(best_flow);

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

pub fn get_point_flow(
    image: &Image,
    channel: usize,
    loc: PixelLoc,
    arrive: i32,
) -> Option<PointFlow> {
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

pub const RHV_X: [i32; 180] = [
    256, 256, 256, 256, 255, 255, 255, 254, 254, 253, 252, 251, 250, 249, 248, 247, 246, 245, 243,
    242, 241, 239, 237, 236, 234, 232, 230, 228, 226, 224, 222, 219, 217, 215, 212, 210, 207, 204,
    202, 199, 196, 193, 190, 187, 184, 181, 178, 175, 171, 168, 165, 161, 158, 154, 150, 147, 143,
    139, 136, 132, 128, 124, 120, 116, 112, 108, 104, 100, 96, 92, 88, 83, 79, 75, 71, 66, 62, 58,
    53, 49, 44, 40, 36, 31, 27, 22, 18, 13, 9, 4, 0, -4, -9, -13, -18, -22, -27, -31, -36, -40,
    -44, -49, -53, -58, -62, -66, -71, -75, -79, -83, -88, -92, -96, -100, -104, -108, -112, -116,
    -120, -124, -128, -132, -136, -139, -143, -147, -150, -154, -158, -161, -165, -168, -171, -175,
    -178, -181, -184, -187, -190, -193, -196, -199, -202, -204, -207, -210, -212, -215, -217, -219,
    -222, -224, -226, -228, -230, -232, -234, -236, -237, -239, -241, -242, -243, -245, -246, -247,
    -248, -249, -250, -251, -252, -253, -254, -254, -255, -255, -255, -256, -256, -256,
];

pub const RHV_Y: [i32; 180] = [
    0, 4, 9, 13, 18, 22, 27, 31, 36, 40, 44, 49, 53, 58, 62, 66, 71, 75, 79, 83, 88, 92, 96, 100,
    104, 108, 112, 116, 120, 124, 128, 132, 136, 139, 143, 147, 150, 154, 158, 161, 165, 168, 171,
    175, 178, 181, 184, 187, 190, 193, 196, 199, 202, 204, 207, 210, 212, 215, 217, 219, 222, 224,
    226, 228, 230, 232, 234, 236, 237, 239, 241, 242, 243, 245, 246, 247, 248, 249, 250, 251, 252,
    253, 254, 254, 255, 255, 255, 256, 256, 256, 256, 256, 256, 256, 255, 255, 255, 254, 254, 253,
    252, 251, 250, 249, 248, 247, 246, 245, 243, 242, 241, 239, 237, 236, 234, 232, 230, 228, 226,
    224, 222, 219, 217, 215, 212, 210, 207, 204, 202, 199, 196, 193, 190, 187, 184, 181, 178, 175,
    171, 168, 165, 161, 158, 154, 150, 147, 143, 139, 136, 132, 128, 124, 120, 116, 112, 108, 104,
    100, 96, 92, 88, 83, 79, 75, 71, 66, 62, 58, 53, 49, 44, 40, 36, 31, 27, 22, 18, 13, 9, 4,
];
