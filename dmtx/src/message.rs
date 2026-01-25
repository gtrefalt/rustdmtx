use crate::types::UNDEFINED;

#[derive(Debug, Clone)]
pub struct Message {
    pub array_size: usize,  // mappingRows * mappingCols
    pub code_size: usize,   // Size of encoded data (data words + error words)
    pub output_size: usize, // Size of buffer used to hold decoded data
    pub output_idx: usize,  // Internal index used to store output progress
    pub pad_count: usize,
    pub fnc1: i32,       // Character to represent FNC1, or DmtxUndefined
    pub array: Vec<u8>,  // Internal representation of Data Matrix modules
    pub code: Vec<u8>,   // Internal storage of code words (data and error)
    pub output: Vec<u8>, // Internal storage of decoded output
}

impl Message {
    pub fn new(size_idx: crate::types::SymbolSize, symbol_format: i32) -> Self {
        let _ = symbol_format; // Unused for now
        let mapping_rows = size_idx.data_region_rows() * size_idx.vert_data_regions();
        let mapping_cols = size_idx.data_region_cols() * size_idx.horiz_data_regions();
        let array_size = (mapping_rows * mapping_cols) as usize;

        let code_size = (size_idx.symbol_data_words()
            + (size_idx.block_error_words() * size_idx.interleaved_blocks()))
            as usize;

        Self {
            array_size,
            code_size,
            output_size: 0,
            output_idx: 0,
            pad_count: 0,
            fnc1: UNDEFINED,
            array: vec![0; array_size],
            code: vec![0; code_size],
            output: Vec::new(),
        }
    }
}
