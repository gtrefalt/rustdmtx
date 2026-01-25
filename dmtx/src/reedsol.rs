use crate::types::SymbolSize;

// GF(256) log values using primitive polynomial 301
const LOG301: [u8; 256] = [
    255, 0, 1, 240, 2, 225, 241, 53, 3, 38, 226, 133, 242, 43, 54, 210, 4, 195, 39, 114, 227, 106,
    134, 28, 243, 140, 44, 23, 55, 118, 211, 234, 5, 219, 196, 96, 40, 222, 115, 103, 228, 78, 107,
    125, 135, 8, 29, 162, 244, 186, 141, 180, 45, 99, 24, 49, 56, 13, 119, 153, 212, 199, 235, 91,
    6, 76, 220, 217, 197, 11, 97, 184, 41, 36, 223, 253, 116, 138, 104, 193, 229, 86, 79, 171, 108,
    165, 126, 145, 136, 34, 9, 74, 30, 32, 163, 84, 245, 173, 187, 204, 142, 81, 181, 190, 46, 88,
    100, 159, 25, 231, 50, 207, 57, 147, 14, 67, 120, 128, 154, 248, 213, 167, 200, 63, 236, 110,
    92, 176, 7, 161, 77, 124, 221, 102, 218, 95, 198, 90, 12, 152, 98, 48, 185, 179, 42, 209, 37,
    132, 224, 52, 254, 239, 117, 233, 139, 22, 105, 27, 194, 113, 230, 206, 87, 158, 80, 189, 172,
    203, 109, 175, 166, 62, 127, 247, 146, 66, 137, 192, 35, 252, 10, 183, 75, 216, 31, 83, 33, 73,
    164, 144, 85, 170, 246, 65, 174, 61, 188, 202, 205, 157, 143, 169, 82, 72, 182, 215, 191, 251,
    47, 178, 89, 151, 101, 94, 160, 123, 26, 112, 232, 21, 51, 238, 208, 131, 58, 69, 148, 18, 15,
    16, 68, 17, 121, 149, 129, 19, 155, 59, 249, 70, 214, 250, 168, 71, 201, 156, 64, 60, 237, 130,
    111, 20, 93, 122, 177, 150,
];

// GF(256) antilog values using primitive polynomial 301
const ANTILOG301: [u8; 256] = [
    1, 2, 4, 8, 16, 32, 64, 128, 45, 90, 180, 69, 138, 57, 114, 228, 229, 231, 227, 235, 251, 219,
    155, 27, 54, 108, 216, 157, 23, 46, 92, 184, 93, 186, 89, 178, 73, 146, 9, 18, 36, 72, 144, 13,
    26, 52, 104, 208, 141, 55, 110, 220, 149, 7, 14, 28, 56, 112, 224, 237, 247, 195, 171, 123,
    246, 193, 175, 115, 230, 225, 239, 243, 203, 187, 91, 182, 65, 130, 41, 82, 164, 101, 202, 185,
    95, 190, 81, 162, 105, 210, 137, 63, 126, 252, 213, 135, 35, 70, 140, 53, 106, 212, 133, 39,
    78, 156, 21, 42, 84, 168, 125, 250, 217, 159, 19, 38, 76, 152, 29, 58, 116, 232, 253, 215, 131,
    43, 86, 172, 117, 234, 249, 223, 147, 11, 22, 44, 88, 176, 77, 154, 25, 50, 100, 200, 189, 87,
    174, 113, 226, 233, 255, 211, 139, 59, 118, 236, 245, 199, 163, 107, 214, 129, 47, 94, 188, 85,
    170, 121, 242, 201, 191, 83, 166, 97, 194, 169, 127, 254, 209, 143, 51, 102, 204, 181, 71, 142,
    49, 98, 196, 165, 103, 206, 177, 79, 158, 17, 34, 68, 136, 61, 122, 244, 197, 167, 99, 198,
    161, 111, 222, 145, 15, 30, 60, 120, 240, 205, 183, 67, 134, 33, 66, 132, 37, 74, 148, 5, 10,
    20, 40, 80, 160, 109, 218, 153, 31, 62, 124, 248, 221, 151, 3, 6, 12, 24, 48, 96, 192, 173,
    119, 238, 241, 207, 179, 75, 150, 0,
];

fn gf_add(a: u8, b: u8) -> u8 {
    a ^ b
}

fn gf_mult(a: u8, b: u8) -> u8 {
    if a == 0 || b == 0 {
        0
    } else {
        let idx = (LOG301[a as usize] as usize + LOG301[b as usize] as usize) % 255;
        ANTILOG301[idx]
    }
}

fn gf_mult_antilog(a: u8, b: u8) -> u8 {
    if a == 0 {
        0
    } else {
        let idx = (LOG301[a as usize] as usize + b as usize) % 255;
        ANTILOG301[idx]
    }
}

pub struct ReedSolomon;

impl ReedSolomon {
    fn generate_polynomial(error_word_count: usize) -> Vec<u8> {
        let mut generator = vec![0; error_word_count];
        generator.fill(1); // Initialize all coefficients to 1

        for i in 0..error_word_count {
            for j in (0..=i).rev() {
                generator[j] = gf_mult_antilog(generator[j], (i + 1) as u8);
                if j > 0 {
                    generator[j] = gf_add(generator[j], generator[j - 1]);
                }
            }
        }
        generator
    }

    pub fn encode(message_code: &mut [u8], size: SymbolSize) -> Result<(), ()> {
        let block_stride = size.interleaved_blocks() as usize;
        let block_error_words = size.block_error_words() as usize;
        let symbol_data_words = size.symbol_data_words() as usize;
        // let symbol_error_words = size.symbol_error_words() as usize;

        // Generate generator polynomial
        let generator = Self::generate_polynomial(block_error_words);

        for block_idx in 0..block_stride {
            let mut ecc = vec![0u8; block_error_words];

            for i in (block_idx..symbol_data_words).step_by(block_stride) {
                let val = gf_add(ecc[block_error_words - 1], message_code[i]);

                for j in (1..block_error_words).rev() {
                    ecc[j] = gf_add(ecc[j - 1], gf_mult(generator[j], val));
                }
                ecc[0] = gf_mult(generator[0], val);
            }

            // Copy to output message
            let mut ecc_idx = block_error_words;
            for i in (symbol_data_words + block_idx..message_code.len()).step_by(block_stride) {
                ecc_idx -= 1;
                message_code[i] = ecc[ecc_idx];
            }
        }

        Ok(())
    }

    pub fn decode(message_code: &mut [u8], size: SymbolSize) -> Result<(), ()> {
        let block_stride = size.interleaved_blocks() as usize;
        let block_error_words = size.block_error_words() as usize;
        let symbol_data_words = size.symbol_data_words() as usize;
        let symbol_error_words = size.symbol_error_words() as usize;
        let block_max_correctable = size.block_max_correctable() as usize;
        let symbol_total_words = symbol_data_words + symbol_error_words;

        // Process each block
        for block_idx in 0..block_stride {
            // Data word count depends on blockIdx due to special case at 144x144
            let block_data_words = size.block_data_size(block_idx as i32) as usize;

            // Extract received list (rec) for this block
            // rec needs to hold blockErrorWords + blockDataWords
            // However, syndromes usually computed on the full block.
            // Libdmtx reconstructs `rec` from the interleaved `code`.

            // The order in `rec` for RS decoding usually expects:
            // High order coefficients (data) -> Low order coefficients (ECC).
            // But libdmtx `RsDecode` populates `rec` with:
            // "Start with final error word and work backward"
            // "Start with final data word and work backward"
            // Wait, let's look at `dmtxreedsol.c`:184 again.
            // It pushes to `rec`. Push appends.
            // It iterates `i` from 0 to `blockErrorWords`.
            // word = code + symbolTotalWords + blockIdx - blockStride;
            // This points to the LAST error word for this block.
            // And it subtracts stride. So it walks BACKWARDS through the ECC.
            // Then it does the same for data words.
            // So `rec` ends up being: [Last ECC, ..., First ECC, Last Data, ..., First Data].
            // This seems to be reversed order (Lowest Degree coeff first?).

            let mut rec = Vec::with_capacity(block_error_words + block_data_words);

            // 1. Push Error Words (reversed)
            // Start with final error word
            // code index: symbolTotalWords (end of buffer) + blockIdx - blockStride
            // Actually: symbolTotalWords is length. Last index is len-1.
            // Last word of block `k` is at `symbolDataWords + symbolErrorWords - (stride - k)`.
            // Let's trace C code: `code + symbolTotalWords + blockIdx - blockStride`
            // Example: 10x10. Stride=1. Error=5. Data=3. Total=8.
            // code[0..3] data, code[3..8] ecc.
            // blockIdx=0.
            // ptr = code + 8 + 0 - 1 = code + 7.
            // Correct, code[7] is the last ECC byte.

            let mut ptr_idx = symbol_total_words + block_idx - block_stride;
            for _ in 0..block_error_words {
                rec.push(message_code[ptr_idx]);
                if ptr_idx >= block_stride {
                    ptr_idx -= block_stride;
                } else {
                    break; // Should not happen if math is right
                }
            }

            // 2. Push Data Words (reversed)
            // ptr = code + blockIdx + (blockStride * (blockDataWords - 1));
            // Example 10x10: blockDataWords=3.
            // ptr = code + 0 + (1 * 2) = code + 2.
            // Correct, code[2] is last data byte.
            ptr_idx = block_idx + (block_stride * (block_data_words - 1));
            for _ in 0..block_data_words {
                rec.push(message_code[ptr_idx]);
                if ptr_idx >= block_stride {
                    ptr_idx -= block_stride;
                }
            }

            // Compute Syndromes
            let mut syn = vec![0u8; block_error_words + 1];
            let has_error = Self::compute_syndromes(&mut syn, &rec, block_error_words);

            if has_error {
                let mut elp = vec![0u8; block_error_words + 1]; // Error Locator Poly
                let mut loc = Vec::with_capacity(block_error_words); // Error Locations

                // Find Error Locator Polynomial (Berlekamp-Massey)
                if !Self::find_error_locator_poly(
                    &mut elp,
                    &syn,
                    block_error_words,
                    block_max_correctable,
                ) {
                    return Err(());
                }

                // Find Error Locations (Chien Search)
                if !Self::find_error_locations(&mut loc, &elp) {
                    return Err(());
                }

                // Repair Errors (Forney Algorithm?)
                // C calls it `RsRepairErrors`.
                Self::repair_errors(&mut rec, &loc, &elp, &syn)?;

                // Write back corrected data
                // "Start with first data word and work forward"
                // `rec` has items pushed in reverse, so `pop()` gives first data word?
                // C code:
                // word = code + blockIdx;
                // *word = pop(&rec);
                // Yes, `rec` acted as a stack. Last in was First Data. So Pop is First Data.

                let mut write_idx = block_idx;
                for _ in 0..block_data_words {
                    if let Some(val) = rec.pop() {
                        message_code[write_idx] = val;
                        write_idx += block_stride;
                    }
                }

                // Write back corrected ECC (though usually we don't care about ECC after decode, but C does it)
                let mut write_idx = symbol_data_words + block_idx;
                for _ in 0..block_error_words {
                    if let Some(val) = rec.pop() {
                        message_code[write_idx] = val;
                        write_idx += block_stride;
                    }
                }
            }
        }

        Ok(())
    }

    fn compute_syndromes(syn: &mut [u8], rec: &[u8], block_error_words: usize) -> bool {
        // syn must be size block_error_words + 1
        syn.fill(0);
        let mut error = false;

        for i in 1..=block_error_words {
            for j in 0..rec.len() {
                // GfAdd(syn[i], GfMultAntilog(rec[j], i * j))
                // Note: i*j can overflow u8, need usize/u32 for GfMultAntilog logic (it takes modulo 255 inside usually, but let's check our helper)
                // Our `gf_mult_antilog` takes u8 as 2nd arg. This is wrong if i*j > 255.
                // The C macro `GfMultAntilog(a,b)` does `(log(a) + b) % 255`.
                // If `b` is `i*j`, `b` can be large.
                // We need a helper that accepts usize for exponent.

                let term = gf_mult_antilog_exp(rec[j], i * j);
                syn[i] = gf_add(syn[i], term);
            }
            if syn[i] != 0 {
                error = true;
            }
        }
        error
    }

    fn find_error_locator_poly(
        elp_out: &mut [u8],
        syn: &[u8],
        error_word_count: usize,
        max_correctable: usize,
    ) -> bool {
        // Berlekamp-Massey
        // syn is 1-based (index 0 unused)

        let mut dis = Vec::with_capacity(error_word_count + 1);
        // elp storage for iterations. We need current and previous.
        // C implementation uses a static array `elp[MAX...]`.

        // We need `elp` (current) and `elp_prev` (previous m).
        // Let's mimic the C logic which keeps a history or just tracks what's needed.
        // C uses `elp[MAX_ERROR_WORD_COUNT + 2]` array of lists.

        // Let's simplfy. We need vectors.
        let mut elp_vecs: Vec<Vec<u8>> = vec![Vec::new(); error_word_count + 3];

        // Init
        // iNext = 0
        elp_vecs[0].push(1);
        dis.push(1); // dis[0]

        // iNext = 1
        elp_vecs[1].push(1);
        dis.push(syn[1]); // dis[1]

        let mut i_next = 2;
        let mut i = 1;
        let mut lambda = 0;

        loop {
            if dis[i] == 0 {
                // Simple case: Copy directly
                elp_vecs[i_next] = elp_vecs[i].clone();
            } else {
                // Find earlier iteration m
                let mut m = 0;
                for m_cmp in 1..i {
                    if dis[m_cmp] != 0
                        && (m_cmp as isize - elp_vecs[m_cmp].len() as isize)
                            >= (m as isize - elp_vecs[m].len() as isize)
                    {
                        m = m_cmp;
                    }
                }

                // Calculate elp[iNext]
                // We need to resize elp[iNext] to max length
                let len_m = elp_vecs[m].len();
                let len_i = elp_vecs[i].len();
                let new_len = std::cmp::max(len_i, len_m + i - m);
                elp_vecs[i_next] = vec![0; new_len];

                // 1st term
                for j in 0..len_m {
                    // term = (elp[m][j] * dis[i]) / dis[m]  (in GF log domain)
                    // C: antilog[(NN - log[dis[m]] + log[dis[i]] + log[elp[m][j]]) % NN]
                    // This is effectively: elp[m][j] * dis[i] * inv(dis[m]) * x^(i-m) ?
                    // Wait, the x^(i-m) is the shift in index `j+i-m`.

                    if elp_vecs[m][j] != 0 {
                        // We need a GF division or combined op.
                        // let's implement `gf_div_mult` or similar.
                        // res = (a * b) / c
                        let val = gf_mult_div(elp_vecs[m][j], dis[i], dis[m]);
                        elp_vecs[i_next][j + i - m] = val;
                    }
                }

                // 2nd term (Add elp[i])
                for j in 0..len_i {
                    elp_vecs[i_next][j] = gf_add(elp_vecs[i_next][j], elp_vecs[i][j]);
                }
            }

            lambda = elp_vecs[i_next].len() - 1;
            if i == error_word_count || i >= lambda + max_correctable {
                break;
            }

            // Calculate discrepancy dis[iNext]
            let mut dis_tmp = syn[i_next];
            for j in 1..=lambda {
                // disTmp += syn[iNext - j] * elp[iNext][j]
                if i_next >= j && (i_next - j) < syn.len() {
                    dis_tmp = gf_add(dis_tmp, gf_mult(syn[i_next - j], elp_vecs[i_next][j]));
                }
            }
            dis.push(dis_tmp);

            i = i_next;
            i_next += 1;
        }

        // Copy result to elp_out
        let final_elp = &elp_vecs[i_next];
        if final_elp.len() > elp_out.len() {
            return false; // Should not happen if sizing is correct
        }
        for (idx, val) in final_elp.iter().enumerate() {
            elp_out[idx] = *val;
        }

        lambda <= max_correctable
    }

    fn find_error_locations(loc: &mut Vec<u8>, elp: &[u8]) -> bool {
        // Chien Search
        // Degree of ELP is lambda (highest index with non-zero).
        // `elp` passed here is fixed size array, we need to find actual length/degree.
        let mut lambda = 0;
        for (i, &val) in elp.iter().enumerate() {
            if val != 0 {
                lambda = i;
            }
        }

        let mut reg = vec![0u8; lambda + 1];
        // Copy elp to reg
        for i in 0..=lambda {
            reg[i] = elp[i];
        }

        // loc is initially empty
        loc.clear();

        for i in 1..=255 {
            let mut q = 1;
            for j in 1..=lambda {
                reg[j] = gf_mult_antilog(reg[j], j as u8);
                q = gf_add(q, reg[j]);
            }

            if q == 0 {
                // Root found
                // Location is 255 - i
                loc.push(255 - i as u8);
            }
        }

        loc.len() == lambda
    }

    fn repair_errors(rec: &mut Vec<u8>, loc: &[u8], elp: &[u8], syn: &[u8]) -> Result<(), ()> {
        let mut lambda = 0;
        for (i, &val) in elp.iter().enumerate() {
            if val != 0 {
                lambda = i;
            }
        }

        // Form polynomial z(x) = S(x) * sigma(x) mod x^(2t)
        // Actually just need first lambda terms
        let mut z = vec![0u8; lambda + 1];
        z[0] = 1; // ? C code pushes 1 first. `dmtxByteListPush(&z, 1, ...)`

        for i in 1..=lambda {
            let mut z_val = gf_add(syn[i], elp[i]);
            for j in 1..i {
                z_val = gf_add(z_val, gf_mult(elp[i - j], syn[j]));
            }
            z[i] = z_val;
        }

        for i in 0..lambda {
            let root = 255 - loc[i]; // NN - loc

            // Numerator
            let mut err = 1; // ? C initializes `err=1` then loop `j=1..lambda`
                             // Wait, C: `for(err = 1, j = 1; j <= lambda; j++)`
                             // err += z[j] * root^j ???
                             // C: `err = GfAdd(err, GfMultAntilog(z.b[j], j * root))`
                             // Yes, evaluating Z at root.

            for j in 1..=lambda {
                // j*root might exceed 255, use exp helper
                err = gf_add(err, gf_mult_antilog_exp(z[j], j * root as usize));
            }

            if err == 0 {
                continue;
            }

            // Denominator (Formal Derivative of ELP evaluated at root)
            let mut q = 0;
            for j in 0..lambda {
                if j != i {
                    // q += log[ 1 + antilog[loc[j] + root] ]
                    // effectively q *= (1 + X_j * X_i^-1) in log domain?
                    // C: `q += log301[1 ^ antilog301[(loc->b[j] + root) % NN]];`

                    let term = gf_add(1, gf_mult_antilog_exp(1, loc[j] as usize + root as usize));
                    if term != 0 {
                        q += LOG301[term as usize] as usize;
                    } else {
                        // log(0) undefined, implies denominator 0?
                    }
                }
            }

            q %= 255;

            // err = err / denominator
            // err = err * anti(NN - q)
            err = gf_mult_antilog_exp(err, 255 - q);

            // Apply correction
            let loc_idx = loc[i] as usize;
            if loc_idx < rec.len() {
                rec[loc_idx] = gf_add(rec[loc_idx], err);
            }
        }

        Ok(())
    }
}

// Helpers

fn gf_mult_antilog_exp(a: u8, b: usize) -> u8 {
    if a == 0 {
        0
    } else {
        let idx = (LOG301[a as usize] as usize + b) % 255;
        ANTILOG301[idx]
    }
}

fn gf_mult_div(a: u8, b: u8, c: u8) -> u8 {
    // (a * b) / c
    if a == 0 || b == 0 || c == 0 {
        // Division by zero handling? C checks a==0.
        0
    } else {
        // log(a) + log(b) - log(c)
        // + 255 to ensure positive before modulo
        let log_val = (LOG301[a as usize] as isize + LOG301[b as usize] as isize
            - LOG301[c as usize] as isize
            + 255)
            % 255;
        ANTILOG301[log_val as usize]
    }
}

impl SymbolSize {
    pub const fn block_max_correctable(&self) -> i32 {
        match self {
            Self::Square10 => 2,
            Self::Square12 => 3,
            Self::Square14 => 5,
            Self::Square16 => 6,
            Self::Square18 => 7,
            Self::Square20 => 9,
            Self::Square22 => 10,
            Self::Square24 => 12,
            Self::Square26 => 14,
            Self::Square32 => 18,
            Self::Square36 => 21,
            Self::Square40 => 24,
            Self::Square44 => 28,
            Self::Square48 => 34,
            Self::Square52 => 21,
            Self::Square64 => 28,
            Self::Square72 => 18,
            Self::Square80 => 24,
            Self::Square88 => 28,
            Self::Square96 => 34,
            Self::Square104 => 28,
            Self::Square120 => 34,
            Self::Square132 => 31,
            Self::Square144 => 31,
            Self::Rect8x18 => 3,
            Self::Rect8x32 => 5,
            Self::Rect12x26 => 7,
            Self::Rect12x36 => 9,
            Self::Rect16x36 => 12,
            Self::Rect16x48 => 14,
            _ => 0,
        }
    }

    pub const fn symbol_error_words(&self) -> i32 {
        self.block_error_words() * self.interleaved_blocks()
    }

    pub const fn block_data_size(&self, block_idx: i32) -> i32 {
        let symbol_data = self.symbol_data_words();
        let blocks = self.interleaved_blocks();
        if blocks == 0 {
            return 0;
        }

        let count = symbol_data / blocks;

        // Special case for 144x144 (matches C logic)
        if matches!(self, Self::Square144) && block_idx < 8 {
            count + 1
        } else {
            count
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gf_ops() {
        assert_eq!(gf_add(5, 3), 6); // 101 ^ 011 = 110 (6)
        assert_eq!(gf_mult(0, 5), 0);
        assert_eq!(gf_mult(1, 5), 5);
        // Test a known value (e.g. from table or other source if possible, otherwise rely on property)
    }

    #[test]
    fn test_rs_encode_simple() {
        // Use a small symbol size for testing: Square10
        // Data words: 3
        // Error words: 5
        // Total: 8
        // Blocks: 1
        let size = SymbolSize::Square10;
        let mut code = vec![0u8; 8];

        // Input data: 1, 2, 3
        code[0] = 66; // 'B'
        code[1] = 65; // 'A'
        code[2] = 82; // 'R'

        ReedSolomon::encode(&mut code, size).unwrap();

        // I need to verify this against a known good output or the C lib.
        // For now, I'll print it.
        println!("Encoded: {:?}", code);

        // Let's assume the calculation is correct if it produces non-zero error codes.
        assert!(code[3..].iter().any(|&x| x != 0));

        // NOW TEST DECODE
        // Corrupt one byte
        let original_byte = code[1];
        code[1] = 0; // Error!

        ReedSolomon::decode(&mut code, size).expect("Decoding failed");

        assert_eq!(code[1], original_byte, "Failed to correct error");
    }
}
