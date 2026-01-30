use crate::decode::DecodeOptions;
use crate::image::Image;

#[derive(Debug)]
pub struct ScanGrid {
    // Set once
    pub min_extent: i32,
    pub max_extent: i32,
    pub x_offset: i32,
    pub y_offset: i32,
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,

    // Reset for each level
    pub total: i32,
    pub extent: i32,
    pub jump_size: i32,
    pub pixel_total: i32,
    pub start_pos: i32,

    // Reset for each cross
    pub pixel_count: i32,
    pub x_center: i32,
    pub y_center: i32,
}

impl ScanGrid {
    pub fn new(img: &Image, opts: &DecodeOptions) -> Self {
        let x_min = opts.x_min;
        let x_max = if opts.x_max > 0 {
            opts.x_max
        } else {
            img.width as i32 - 1
        };
        let y_min = opts.y_min;
        let y_max = if opts.y_max > 0 {
            opts.y_max
        } else {
            img.height as i32 - 1
        };

        let width = x_max - x_min;
        let height = y_max - y_min;

        // Determine max extent (power of 2 minus 1)
        let mut max_extent = 1;
        while max_extent < width || max_extent < height {
            max_extent = max_extent * 2 + 1;
        }

        // This makes scan extremely sparse for small images if not tuned.
        // For 90x90, max_extent might be 127.
        // x_offset = -18.
        // level 1: extent 127. jump 128. center=63.
        // level 2: extent 63. jump 64. centers 31, 95.
        // level 3: extent 31. jump 32. centers 15, 47, 79.
        // ...
        // We need to ensure we hit the L-finder.

        let x_offset = x_min + (width - max_extent) / 2;
        let y_offset = y_min + (height - max_extent) / 2;

        // let _min_extent = 1 << (opts.scan_gap.max(1) - 1);
        let min_extent = 1 << (opts.scan_gap.max(1) - 1); // e.g., 1 for gap 1

        let mut grid = Self {
            min_extent,

            max_extent,
            x_offset,
            y_offset,
            x_min,
            x_max,
            y_min,
            y_max,
            total: 0,
            extent: 0,
            jump_size: 0,
            pixel_total: 0,
            start_pos: 0,
            pixel_count: 0,
            x_center: 0,
            y_center: 0,
        };

        grid.set_level(max_extent);
        grid
    }

    fn set_level(&mut self, extent: i32) {
        self.extent = extent;
        self.jump_size = extent + 1;
        self.total = (self.max_extent + 1) / self.jump_size;
        self.total *= self.total; // Square it
        self.pixel_total = 2 * self.extent - 1;
        self.start_pos = self.extent / 2;

        self.pixel_count = 0;
        self.x_center = self.start_pos;
        self.y_center = self.start_pos;
    }

    pub fn pop_grid_location(&mut self) -> Option<(i32, i32)> {
        loop {
            if self.pixel_count >= self.pixel_total {
                // Next Cross
                self.x_center += self.jump_size;
                if self.x_center > self.max_extent {
                    self.x_center = self.start_pos;
                    self.y_center += self.jump_size;
                }

                if self.y_center > self.max_extent {
                    // Next Level
                    let next_extent = self.extent / 2;
                    if next_extent < self.min_extent {
                        return None; // Done
                    }
                    self.set_level(next_extent);
                    continue;
                }
                self.pixel_count = 0;
            }

            // Calculate pixel coordinate in grid space
            // Pattern: Horizontal then Vertical
            // 0..extent-1: Horizontal segment
            // extent..2*extent-1: Vertical segment (skipping center)

            let (x_rel, y_rel) = if self.pixel_count < self.extent {
                // Horizontal: (-extent/2 + count, 0)
                (self.pixel_count - self.extent / 2, 0)
            } else {
                // Vertical: (0, -extent/2 + (count - extent))
                // Note: count=extent is the first vertical pixel.
                // If extent=3 (cross 5 pixels). center=1.
                // 0: (0-1, 0) = (-1, 0)
                // 1: (1-1, 0) = (0, 0) -> Center
                // 2: (2-1, 0) = (1, 0)
                // 3: (0, 3-3 - 1) = (0, -1)
                // 4: (0, 4-3 - 1) = (0, 0) -> Center (Duplicate? C avoids duplicate)
                // In C:
                // if(grid->pixelCount < grid->extent) {
                //    x = grid->xCenter + grid->pixelCount - grid->extent / 2;
                //    y = grid->yCenter;
                // } else {
                //    x = grid->xCenter;
                //    y = grid->yCenter + grid->pixelCount - grid->extent - grid->extent / 2;
                //    if(y >= grid->yCenter) y++;
                // }

                (0, self.pixel_count - self.extent - self.extent / 2)
            };

            let x_final = self.x_center + x_rel;
            let mut y_final = self.y_center + y_rel;

            // Adjust for skipping center in vertical pass
            if self.pixel_count >= self.extent && y_final >= self.y_center {
                y_final += 1;
            }

            self.pixel_count += 1;

            // Map to image coordinates
            let x_img = x_final + self.x_offset;
            let y_img = y_final + self.y_offset;

            // Boundary Check
            if x_img >= self.x_min
                && x_img <= self.x_max
                && y_img >= self.y_min
                && y_img <= self.y_max
            {
                return Some((x_img, y_img));
            }
        }
    }
}
