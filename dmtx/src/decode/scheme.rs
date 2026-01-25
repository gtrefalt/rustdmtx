use crate::message::Message;
use crate::types::Scheme;

pub fn decode_data_stream(
    msg: &mut Message,
    _size_idx: crate::types::SymbolSize,
    _output_start: usize,
) -> Result<(), ()> {
    let mut ptr_idx = 0;
    let end_idx = msg.code.len(); // Using full code buffer? Or just data part?
                                  // Libdmtx uses msg->code which contains repaired data + ECC.
                                  // Decoding only needs data part usually, but sometimes streams cross boundaries?
                                  // Actually, RS decode writes back to `msg.code`.
                                  // We iterate `msg.code`.

    let mut scheme = Scheme::Ascii;

    while ptr_idx < end_idx {
        match scheme {
            Scheme::Ascii => {
                ptr_idx = decode_scheme_ascii(msg, ptr_idx, end_idx)?;
            }
            _ => return Err(()), // Not implemented
        }

        // If we reach padding or end
        // ASCII encoding typically ends with padding (129).
        // decode_scheme_ascii should handle mode switching or return new ptr.

        // Break if done (how do we know? Pad char detected)
        if ptr_idx >= end_idx {
            break;
        }
    }

    Ok(())
}

fn decode_scheme_ascii(msg: &mut Message, mut ptr_idx: usize, end_idx: usize) -> Result<usize, ()> {
    while ptr_idx < end_idx {
        let v = msg.code[ptr_idx];
        ptr_idx += 1;

        if v == 0 {
            // Error or invalid?
            continue;
        } else if v <= 128 {
            // ASCII character (v - 1)
            msg.output.push(v - 1);
        } else if v == 129 {
            // Pad
            return Ok(end_idx); // Stop decoding
        } else if v <= 229 {
            // 2-digit pairs
            let val = v - 130;
            let d1 = val / 10;
            let d2 = val % 10;
            msg.output.push(d1 + b'0');
            msg.output.push(d2 + b'0');
        } else {
            // Latch/Shift codes
            match v {
                230 => {
                    /* Latch C40 */
                    return Err(());
                }
                231 => {
                    /* Latch Base256 */
                    return Err(());
                }
                232 => { /* FNC1 */ }
                233 | 234 => { /* Structured Append / Reader Programming */ }
                235 => {
                    /* Upper Shift */
                    if ptr_idx >= end_idx {
                        return Err(());
                    }
                    let next = msg.code[ptr_idx];
                    ptr_idx += 1;
                    msg.output.push(next.wrapping_add(127)); // Upper shift logic
                }
                _ => {} // Macros, etc.
            }
        }
    }
    Ok(ptr_idx)
}
