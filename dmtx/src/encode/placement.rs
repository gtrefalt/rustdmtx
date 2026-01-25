use crate::message::Message;
use crate::types::{SymbolSize, MODULE_ASSIGNED, MODULE_ON_RGB, MODULE_VISITED};

const MASK_BIT_1: u8 = 1 << 7;
const MASK_BIT_2: u8 = 1 << 6;
const MASK_BIT_3: u8 = 1 << 5;
const MASK_BIT_4: u8 = 1 << 4;
const MASK_BIT_5: u8 = 1 << 3;
const MASK_BIT_6: u8 = 1 << 2;
const MASK_BIT_7: u8 = 1 << 1;
const MASK_BIT_8: u8 = 1 << 0;

pub fn place_modules(message: &mut Message, size_idx: SymbolSize) {
    let mapping_rows = size_idx.data_region_rows() * size_idx.vert_data_regions();
    let mapping_cols = size_idx.data_region_cols() * size_idx.horiz_data_regions();

    // Ensure array is large enough and zeroed (except visited/assigned if reused, but here new)
    message.array.fill(0);

    let module_on_color = MODULE_ON_RGB;

    let mut chr = 0;
    let mut row = 4;
    let mut col = 0;

    let rows = mapping_rows as isize;
    let cols = mapping_cols as isize;

    loop {
        // Special corner cases
        if row == rows && col == 0 {
            pattern_shape_special1(message, rows, cols, message.code[chr], module_on_color);
            chr += 1;
        } else if row == rows - 2 && col == 0 && cols % 4 != 0 {
            pattern_shape_special2(message, rows, cols, message.code[chr], module_on_color);
            chr += 1;
        } else if row == rows - 2 && col == 0 && cols % 8 == 4 {
            pattern_shape_special3(message, rows, cols, message.code[chr], module_on_color);
            chr += 1;
        } else if row == rows + 4 && col == 2 && cols % 8 == 0 {
            pattern_shape_special4(message, rows, cols, message.code[chr], module_on_color);
            chr += 1;
        }

        // Sweep upward diagonally
        loop {
            if row < rows && col >= 0 && !is_visited(message, rows, cols, row, col) {
                pattern_shape_standard(
                    message,
                    rows,
                    cols,
                    row,
                    col,
                    message.code[chr],
                    module_on_color,
                );
                chr += 1;
            }
            row -= 2;
            col += 2;
            if row < 0 || col >= cols {
                break;
            }
        }
        row += 1;
        col += 3;

        // Sweep downward diagonally
        loop {
            if row >= 0 && col < cols && !is_visited(message, rows, cols, row, col) {
                pattern_shape_standard(
                    message,
                    rows,
                    cols,
                    row,
                    col,
                    message.code[chr],
                    module_on_color,
                );
                chr += 1;
            }
            row += 2;
            col -= 2;
            if row >= rows || col < 0 {
                break;
            }
        }
        row += 3;
        col += 1;

        if row >= rows && col >= cols {
            break;
        }
    }

    // Fill fixed pattern if lower right corner is untouched
    if !is_visited(message, rows, cols, rows - 1, cols - 1) {
        let idx = ((rows - 1) * cols + (cols - 1)) as usize;
        message.array[idx] |= module_on_color;

        let idx2 = ((rows * cols) - cols - 2) as usize;
        message.array[idx2] |= module_on_color;
    }
}

pub fn extract_codewords(message: &mut Message, size_idx: SymbolSize) {
    let mapping_rows = size_idx.data_region_rows() * size_idx.vert_data_regions();
    let mapping_cols = size_idx.data_region_cols() * size_idx.horiz_data_regions();

    // Reset visited status in array (assuming populated with MODULE_ON_RGB only, or clearing visited bits)
    // Actually `populate_array` sets MODULE_ON_RGB. It does NOT set VISITED or ASSIGNED.
    // So we can use VISITED bits to track progress.
    // Ensure VISITED bits are clear.
    for i in 0..message.array.len() {
        message.array[i] &= !MODULE_VISITED;
        // message.array[i] &= !MODULE_ASSIGNED;
    }

    // println!("Extracting codewords... Array size: {}", message.array.len());

    let mut chr = 0;
    let mut row = 4;
    let mut col = 0;

    let rows = mapping_rows as isize;
    let cols = mapping_cols as isize;

    loop {
        // Special corner cases
        if row == rows && col == 0 {
            message.code[chr] = pick_shape_special1(message, rows, cols);
            chr += 1;
        } else if row == rows - 2 && col == 0 && cols % 4 != 0 {
            message.code[chr] = pick_shape_special2(message, rows, cols);
            chr += 1;
        } else if row == rows - 2 && col == 0 && cols % 8 == 4 {
            message.code[chr] = pick_shape_special3(message, rows, cols);
            chr += 1;
        } else if row == rows + 4 && col == 2 && cols % 8 == 0 {
            message.code[chr] = pick_shape_special4(message, rows, cols);
            chr += 1;
        }

        // Sweep upward diagonally
        loop {
            if row < rows && col >= 0 && !is_visited(message, rows, cols, row, col) {
                message.code[chr] = pick_shape_standard(message, rows, cols, row, col);
                chr += 1;
            }
            row -= 2;
            col += 2;
            if row < 0 || col >= cols {
                break;
            }
        }
        row += 1;
        col += 3;

        // Sweep downward diagonally
        loop {
            if row >= 0 && col < cols && !is_visited(message, rows, cols, row, col) {
                message.code[chr] = pick_shape_standard(message, rows, cols, row, col);
                chr += 1;
            }
            row += 2;
            col -= 2;
            if row >= rows || col < 0 {
                break;
            }
        }
        row += 3;
        col += 1;

        if row >= rows && col >= cols {
            break;
        }
    }
}

fn pick_module(
    message: &mut Message,
    rows: isize,
    cols: isize,
    mut r: isize,
    mut c: isize,
    mask: u8,
) -> u8 {
    if r < 0 {
        r += rows;
        c += 4 - ((rows + 4) % 8);
    }
    if c < 0 {
        c += cols;
        r += 4 - ((cols + 4) % 8);
    }

    if r >= 0 && r < rows && c >= 0 && c < cols {
        let idx = (r * cols + c) as usize;

        // Mark visited
        message.array[idx] |= MODULE_VISITED; // Use specific bit

        if (message.array[idx] & MODULE_ON_RGB) != 0 {
            return mask;
        }
    }
    0
}

fn pick_shape_standard(msg: &mut Message, rows: isize, cols: isize, r: isize, c: isize) -> u8 {
    let mut v = 0;
    v |= pick_module(msg, rows, cols, r - 2, c - 2, MASK_BIT_1);
    v |= pick_module(msg, rows, cols, r - 2, c - 1, MASK_BIT_2);
    v |= pick_module(msg, rows, cols, r - 1, c - 2, MASK_BIT_3);
    v |= pick_module(msg, rows, cols, r - 1, c - 1, MASK_BIT_4);
    v |= pick_module(msg, rows, cols, r - 1, c, MASK_BIT_5);
    v |= pick_module(msg, rows, cols, r, c - 2, MASK_BIT_6);
    v |= pick_module(msg, rows, cols, r, c - 1, MASK_BIT_7);
    v |= pick_module(msg, rows, cols, r, c, MASK_BIT_8);
    v
}

fn pick_shape_special1(msg: &mut Message, rows: isize, cols: isize) -> u8 {
    let mut v = 0;
    v |= pick_module(msg, rows, cols, rows - 1, 0, MASK_BIT_1);
    v |= pick_module(msg, rows, cols, rows - 1, 1, MASK_BIT_2);
    v |= pick_module(msg, rows, cols, rows - 1, 2, MASK_BIT_3);
    v |= pick_module(msg, rows, cols, 0, cols - 2, MASK_BIT_4);
    v |= pick_module(msg, rows, cols, 0, cols - 1, MASK_BIT_5);
    v |= pick_module(msg, rows, cols, 1, cols - 1, MASK_BIT_6);
    v |= pick_module(msg, rows, cols, 2, cols - 1, MASK_BIT_7);
    v |= pick_module(msg, rows, cols, 3, cols - 1, MASK_BIT_8);
    v
}

fn pick_shape_special2(msg: &mut Message, rows: isize, cols: isize) -> u8 {
    let mut v = 0;
    v |= pick_module(msg, rows, cols, rows - 3, 0, MASK_BIT_1);
    v |= pick_module(msg, rows, cols, rows - 2, 0, MASK_BIT_2);
    v |= pick_module(msg, rows, cols, rows - 1, 0, MASK_BIT_3);
    v |= pick_module(msg, rows, cols, 0, cols - 4, MASK_BIT_4);
    v |= pick_module(msg, rows, cols, 0, cols - 3, MASK_BIT_5);
    v |= pick_module(msg, rows, cols, 0, cols - 2, MASK_BIT_6);
    v |= pick_module(msg, rows, cols, 0, cols - 1, MASK_BIT_7);
    v |= pick_module(msg, rows, cols, 1, cols - 1, MASK_BIT_8);
    v
}

fn pick_shape_special3(msg: &mut Message, rows: isize, cols: isize) -> u8 {
    let mut v = 0;
    v |= pick_module(msg, rows, cols, rows - 3, 0, MASK_BIT_1);
    v |= pick_module(msg, rows, cols, rows - 2, 0, MASK_BIT_2);
    v |= pick_module(msg, rows, cols, rows - 1, 0, MASK_BIT_3);
    v |= pick_module(msg, rows, cols, 0, cols - 2, MASK_BIT_4);
    v |= pick_module(msg, rows, cols, 0, cols - 1, MASK_BIT_5);
    v |= pick_module(msg, rows, cols, 1, cols - 1, MASK_BIT_6);
    v |= pick_module(msg, rows, cols, 2, cols - 1, MASK_BIT_7);
    v |= pick_module(msg, rows, cols, 3, cols - 1, MASK_BIT_8);
    v
}

fn pick_shape_special4(msg: &mut Message, rows: isize, cols: isize) -> u8 {
    let mut v = 0;
    v |= pick_module(msg, rows, cols, rows - 1, 0, MASK_BIT_1);
    v |= pick_module(msg, rows, cols, rows - 1, cols - 1, MASK_BIT_2);
    v |= pick_module(msg, rows, cols, 0, cols - 3, MASK_BIT_3);
    v |= pick_module(msg, rows, cols, 0, cols - 2, MASK_BIT_4);
    v |= pick_module(msg, rows, cols, 0, cols - 1, MASK_BIT_5);
    v |= pick_module(msg, rows, cols, 1, cols - 3, MASK_BIT_6);
    v |= pick_module(msg, rows, cols, 1, cols - 2, MASK_BIT_7);
    v |= pick_module(msg, rows, cols, 1, cols - 1, MASK_BIT_8);
    v
}

fn is_visited(message: &Message, rows: isize, cols: isize, r: isize, c: isize) -> bool {
    if r < 0 || r >= rows || c < 0 || c >= cols {
        return false;
    }
    let idx = (r * cols + c) as usize;
    (message.array[idx] & MODULE_VISITED) != 0
}

fn place_module(
    message: &mut Message,
    rows: isize,
    cols: isize,
    mut r: isize,
    mut c: isize,
    codeword: u8,
    mask: u8,
    module_on_color: u8,
) {
    if r < 0 {
        r += rows;
        c += 4 - ((rows + 4) % 8);
    }
    if c < 0 {
        c += cols;
        r += 4 - ((cols + 4) % 8);
    }

    // Wrap check (implicit in logic but good to verify bounds)
    // Actually the logic above handles the wrapping for the Utah shape.
    // We assume r, c are now valid inside the matrix.

    if r >= 0 && r < rows && c >= 0 && c < cols {
        let idx = (r * cols + c) as usize;
        if (message.array[idx] & MODULE_ASSIGNED) == 0 {
            if (codeword & mask) != 0 {
                message.array[idx] |= module_on_color;
            }
            message.array[idx] |= MODULE_ASSIGNED;
        }
        message.array[idx] |= MODULE_VISITED;
    }
}

fn pattern_shape_standard(
    msg: &mut Message,
    rows: isize,
    cols: isize,
    r: isize,
    c: isize,
    codeword: u8,
    color: u8,
) {
    place_module(msg, rows, cols, r - 2, c - 2, codeword, MASK_BIT_1, color);
    place_module(msg, rows, cols, r - 2, c - 1, codeword, MASK_BIT_2, color);
    place_module(msg, rows, cols, r - 1, c - 2, codeword, MASK_BIT_3, color);
    place_module(msg, rows, cols, r - 1, c - 1, codeword, MASK_BIT_4, color);
    place_module(msg, rows, cols, r - 1, c, codeword, MASK_BIT_5, color);
    place_module(msg, rows, cols, r, c - 2, codeword, MASK_BIT_6, color);
    place_module(msg, rows, cols, r, c - 1, codeword, MASK_BIT_7, color);
    place_module(msg, rows, cols, r, c, codeword, MASK_BIT_8, color);
}

fn pattern_shape_special1(msg: &mut Message, rows: isize, cols: isize, codeword: u8, color: u8) {
    place_module(msg, rows, cols, rows - 1, 0, codeword, MASK_BIT_1, color);
    place_module(msg, rows, cols, rows - 1, 1, codeword, MASK_BIT_2, color);
    place_module(msg, rows, cols, rows - 1, 2, codeword, MASK_BIT_3, color);
    place_module(msg, rows, cols, 0, cols - 2, codeword, MASK_BIT_4, color);
    place_module(msg, rows, cols, 0, cols - 1, codeword, MASK_BIT_5, color);
    place_module(msg, rows, cols, 1, cols - 1, codeword, MASK_BIT_6, color);
    place_module(msg, rows, cols, 2, cols - 1, codeword, MASK_BIT_7, color);
    place_module(msg, rows, cols, 3, cols - 1, codeword, MASK_BIT_8, color);
}

fn pattern_shape_special2(msg: &mut Message, rows: isize, cols: isize, codeword: u8, color: u8) {
    place_module(msg, rows, cols, rows - 3, 0, codeword, MASK_BIT_1, color);
    place_module(msg, rows, cols, rows - 2, 0, codeword, MASK_BIT_2, color);
    place_module(msg, rows, cols, rows - 1, 0, codeword, MASK_BIT_3, color);
    place_module(msg, rows, cols, 0, cols - 4, codeword, MASK_BIT_4, color);
    place_module(msg, rows, cols, 0, cols - 3, codeword, MASK_BIT_5, color);
    place_module(msg, rows, cols, 0, cols - 2, codeword, MASK_BIT_6, color);
    place_module(msg, rows, cols, 0, cols - 1, codeword, MASK_BIT_7, color);
    place_module(msg, rows, cols, 1, cols - 1, codeword, MASK_BIT_8, color);
}

fn pattern_shape_special3(msg: &mut Message, rows: isize, cols: isize, codeword: u8, color: u8) {
    place_module(msg, rows, cols, rows - 3, 0, codeword, MASK_BIT_1, color);
    place_module(msg, rows, cols, rows - 2, 0, codeword, MASK_BIT_2, color);
    place_module(msg, rows, cols, rows - 1, 0, codeword, MASK_BIT_3, color);
    place_module(msg, rows, cols, 0, cols - 2, codeword, MASK_BIT_4, color);
    place_module(msg, rows, cols, 0, cols - 1, codeword, MASK_BIT_5, color);
    place_module(msg, rows, cols, 1, cols - 1, codeword, MASK_BIT_6, color);
    place_module(msg, rows, cols, 2, cols - 1, codeword, MASK_BIT_7, color);
    place_module(msg, rows, cols, 3, cols - 1, codeword, MASK_BIT_8, color);
}

fn pattern_shape_special4(msg: &mut Message, rows: isize, cols: isize, codeword: u8, color: u8) {
    place_module(msg, rows, cols, rows - 1, 0, codeword, MASK_BIT_1, color);
    place_module(
        msg,
        rows,
        cols,
        rows - 1,
        cols - 1,
        codeword,
        MASK_BIT_2,
        color,
    );
    place_module(msg, rows, cols, 0, cols - 3, codeword, MASK_BIT_3, color);
    place_module(msg, rows, cols, 0, cols - 2, codeword, MASK_BIT_4, color);
    place_module(msg, rows, cols, 0, cols - 1, codeword, MASK_BIT_5, color);
    place_module(msg, rows, cols, 1, cols - 3, codeword, MASK_BIT_6, color);
    place_module(msg, rows, cols, 1, cols - 2, codeword, MASK_BIT_7, color);
    place_module(msg, rows, cols, 1, cols - 1, codeword, MASK_BIT_8, color);
}
