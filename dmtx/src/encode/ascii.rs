use crate::message::Message;
use crate::types::SymbolSize;

pub fn encode_ascii(message: &mut Message, data: &[u8], size: SymbolSize) -> Result<(), ()> {
    let mut input_idx = 0;
    let mut output_idx = 0;
    let max_capacity = size.symbol_data_words() as usize;

    while input_idx < data.len() {
        if output_idx >= max_capacity {
            return Err(()); // Overflow
        }

        let c = data[input_idx];

        // Check for double digit optimization
        if is_digit(c) && input_idx + 1 < data.len() && is_digit(data[input_idx + 1]) {
            let d1 = c - b'0';
            let d2 = data[input_idx + 1] - b'0';
            let val = d1 * 10 + d2;
            message.code[output_idx] = 130 + val;
            output_idx += 1;
            input_idx += 2;
        } else {
            // Basic ASCII encoding
            // TODO: Handle extended ASCII (> 127) using Upper Shift (235)
            message.code[output_idx] = c.wrapping_add(1);
            output_idx += 1;
            input_idx += 1;
        }
    }

    // Pad remaining space
    if output_idx < max_capacity {
        message.code[output_idx] = 129; // Pad
        output_idx += 1;
        while output_idx < max_capacity {
            // Randomized padding
            let r = 149u8
                .wrapping_mul(((output_idx + 1) % 253) as u8)
                .wrapping_add(1)
                .wrapping_rem(254)
                .wrapping_add(1);
            message.code[output_idx] = 129u8.wrapping_add(r);
            output_idx += 1;
        }
    }

    message.output_idx = output_idx;
    Ok(())
}

fn is_digit(b: u8) -> bool {
    b >= b'0' && b <= b'9'
}
