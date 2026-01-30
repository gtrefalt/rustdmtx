# rustdmtx Development Plan

## Goal
Create a production-grade, pure Rust rewrite of `libdmtx` (Data Matrix barcode library) with a compatible CLI. The reference C implementation is in `libdmtx` folder! Check there for implementation details when re-implementing the functions.

## Workspace Structure
- **Workspace Root**: `rustdmtx/`
- **Library Crate**: `dmtx` (Core logic)
- **Binary Crate**: `dmtx-cli` (CLI tools `dmtx-read`, `dmtx-write`)

## Modules & Architecture (`dmtx`)
1.  **`src/types.rs`**: Core enums (`DmtxScheme`, `DmtxSymbolSize`), constants, and `DmtxTime`.
2.  **`src/geometry.rs`**: `Vector2` and `Matrix3` implementations (Port of `dmtxvector2.c`, `dmtxmatrix3.c`).
3.  **`src/image.rs`**: Image buffer abstraction, pixel packing/unpacking (Port of `dmtximage.c`).
4.  **`src/reedsol.rs`**: Reed-Solomon error correction (Port of `dmtxreedsol.c`).
5.  **`src/encode/`**:
    *   `ascii.rs`, `c40.rs`, `text.rs`, `x12.rs`, `edifact.rs`, `base256.rs`
    *   `placement.rs`: Module placement logic (`dmtxplacemod.c`)
6.  **`src/decode/`**:
    *   `region.rs`: Scan grid, edge detection, and region fitting (`dmtxregion.c`).
    *   `scheme.rs`: Decoding of data streams.

## CLI Architecture (`dmtx-cli`)
- Uses `clap` for argument parsing.
- Uses `image` crate for loading/saving PNG, JPG, etc.
- **`bin/dmtx-read.rs`**: Mimics `dmtxread`.
- **`bin/dmtx-write.rs`**: Mimics `dmtxwrite`.

## Testing Strategy
1.  **Unit Tests**:
    *   Geometry operations (Vector/Matrix math).
    *   Reed-Solomon encoding/decoding consistency.
    *   Pixel access safety.
2.  **Regression Tests**:
    *   Decode existing `libdmtx` test images (`libdmtx/test/compare_test/compare_siemens/*.png`).
3.  **End-to-End (E2E) Cross-Verification**:
    *   **Rust Write -> C Read**: Generate with `rustdmtx`, verify with `dmtxread`.
    *   **C Write -> Rust Read**: Generate with `dmtxwrite`, verify with `rustdmtx`.

## Implementation Roadmap
1.  **Setup**: Initialize workspace, `Cargo.toml`, and basic types.
2.  **Core Math**: Implement Geometry and Reed-Solomon with tests.
3.  **Image Handling**: Implement safe image buffer access.
4.  **Encoding**: Implement ASCII encoding and module placement.
5.  **CLI (Write)**: Implement `dmtx-write` prototype.
6.  **Decoding**: Implement Region Detection and decoding logic.
7.  **CLI (Read)**: Implement `dmtx-read` prototype.
8.  **Validation**: Run E2E cross-verification script.
