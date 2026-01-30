# RustDMTX Progress Report

## Project Overview
This project aims to be a pure Rust port of the `libdmtx` library for reading and writing Data Matrix 2D barcodes. The goal is to provide safe, idiomatic, and performant Rust equivalents for the core encoding and decoding logic found in the C library.

## Completed Components

### 1. Image Handling (`dmtx::image`)
*   **`Image` Struct**: Implemented a generic image container supporting various pixel packings.
*   **Pixel Access**: Safe `get_pixel_value` and `set_pixel_value` methods handling bounds checking.
*   **Coordinate System**: 
    *   Internally treats `(0,0)` as the **bottom-left** corner (Cartesian), matching `libdmtx` logic.
    *   Handles mapping from standard Top-Down image buffers (like `image` crate) to this internal representation via `image_flip` logic.
*   **Packings**: Partial support for `8bpp` (Gray) and `Rgb24bpp` (RGB).

### 2. Geometry & Math (`dmtx::geometry`)
*   **`Vector2`**: Basic 2D vector operations (add, sub, scale, cross product, magnitude).
*   **`Matrix3`**: 3x3 Homogeneous transformation matrix implementation.
    *   Identity, Translate, Scale, Rotate, Shear.
    *   `multiply_vector` for coordinate transformation.
    *   **`Matrix3::fit`**: Implemented the perspective transform solver (Heckbert's mapping) to map a unit square (symbol space) to an arbitrary quadrilateral in the image (region space).

### 3. Reed-Solomon Error Correction (`dmtx::reedsol`)
*   **Galois Field**: Implemented GF(256) arithmetic (log/exp tables) matching Data Matrix standard (0x12d modulus).
*   **Encoding**: `RsEncode` generates error correction codewords for a data block.
*   **Decoding**: `RsDecode` implements the Berlekamp-Massey algorithm to locate and correct errors.
    *   Syndrome calculation.
    *   Error locator polynomial finding.
    *   Error location and magnitude calculation.
    *   Correction application.

### 4. Encoding Pipeline (`dmtx::encode`)
*   **`Encoder` Struct**: configuration for margin, module size, and requested symbol size.
*   **ASCII Scheme**: Implemented `encode_ascii` for basic data compaction (double-digit pairs, standard ASCII).
*   **Module Placement**: Implemented `placement::place_modules` which maps codewords to the bit-grid using the standard "Utah" shape traversal.
*   **Rendering**: Generates an `Image` buffer from the populated message array, handling scaling and margins.
*   **CLI**: `dmtx-write` tool implemented to generate PNGs from stdin/arguments.

### 5. Decoding Pipeline (`dmtx::decode`)
*   **`Decoder` Struct**: Main entry point managing image, scan grid, and options.
*   **Region Detection (`dmtx::decode::region`)**:
    *   `seek_edge`: Finds high-contrast transitions.
    *   `trail_blaze`: Traces edges to find connected segments.
    *   `matrix_region_seek`: Heuristic to identify the "L-finder" pattern of a Data Matrix.
        *   Finds "strongest neighbor" edges.
        *   Identifies corners using `trace_perpendicular`.
        *   **Aspect Ratio Check**: Filters out invalid/distorted artifacts (e.g. 1:12 strips).
*   **Geometry Mapping**:
    *   `update_corners`: Updates the `fit2raw` transform matrix based on detected corners (`p00`, `p10`, `p11`, `p01`).
    *   `read_module_color`: Uses the transform to sample grid centers from the image.
*   **Module Extraction**:
    *   `populate_array`: Scans the logical grid (symbol rows/cols), samples image pixels, and populates the `Message` module array.
    *   **Inverse Placement**: `extract_codewords` (mirroring `place_modules`) extracts logical bytes from the bit-grid.
*   **Robustness Strategy**:
    *   **Size Iteration**: Since `count_jumps` (timing pattern sizing) can be unreliable on noise, the decoder brute-forces common Symbol Sizes (Square10 to Square24, Rect8x18, etc.) if detection is ambiguous.
    *   **Orientation Search**: Tries 4 combinations per size:
        1.  Standard Orientation / Standard Array
        2.  Standard Orientation / Flipped Array
        3.  Swapped Orientation (Transpose) / Standard Array
        4.  Swapped Orientation / Flipped Array
    *   **Candidate Selection**: Scores all successful RS decodes based on the number of printable ASCII characters and returns the best match.

### 6. CLI Tools
*   **`dmtx-read`**: Reads an image file, detects barcode, and prints the decoded message.
    *   Visualizes detected region coordinates.
    *   Iterates through potential decoding candidates.

## Recent Progress (January 2026)

Work has begun on porting the Hough Transform logic from `dmtxregion.c` to `dmtx/src/decode/region.rs` to replace the simple `trail_blaze` heuristic.

*   **Data Structures**: The `Region` struct has been updated to include the `hough` and `hough_devn` accumulator arrays required for the transform. The `Region::new` constructor was updated to initialize these arrays.
*   **`find_best_solid_line` Porting**: A new function, `find_best_solid_line`, has been added to `region.rs`. The initial (and most critical) part of the C logic has been ported: the function now iterates through a chain of edge pixels and correctly populates the `hough` accumulator array.

This lays the groundwork for completing the line-fitting logic, which is the next step toward robust barcode detection.

## Current Status & How to Help

### Verification & Comparison
We have achieved a "functional skeleton". The library compiles, tests pass, and it can decode specific reference images. However, it struggles with generated images or noise due to imprecise region detection.

To verify and help debug:
1.  **Generate a Test Image**:
    ```bash
    echo -n "123456" | cargo run --bin dmtx-write -- -o test.png
    ```
2.  **Decode with Rust Implementation**:
    ```bash
    cargo run --bin dmtx-read -- --input test.png
    ```
    *   *Success*: Prints "Decoded message: 123456".
    *   *Failure*: Prints garbage or finds incorrect region size (e.g. Square10 instead of Square12).
3.  **Compare with C Implementation**:
    Ensure you have `dmtxread` installed (from libdmtx-utils).
    ```bash
    dmtxread test.png
    ```
    If `dmtxread` works but `dmtx-read` fails, the issue is likely in the Rust region detection precision.

### Missing Decoding Logic (Porting Tasks)
The current `matrix_region_seek` is a simplified heuristic. To achieve parity with `libdmtx`, the following components from `dmtxregion.c` MUST be ported:

1.  **Hough Transform Line Fitting (`FindBestSolidLine`)**:
    *   *Current*: `trail_blaze` simply follows the strongest neighbor pixel-by-pixel. This gets distracted by noise and jagged edges.
    *   *Required*: Implement the Hough transform accumulator logic found in `FindBestSolidLine`. This aggregates pixel edge evidence to find the *best fitting straight line* for the L-finder legs. This is crucial for precise corner coordinates.

2.  **Refined Edge Tracing (`TrailBlazeContinuous`, `TrailBlazeGapped`)**:
    *   *Current*: Simple loop.
    *   *Required*: The C implementation has sophisticated logic to handle gaps in the finder pattern and verify the "solidness" of the line.

3.  **Region Alignment (`MatrixRegionAlignCalibEdge`)**:
    *   *Current*: We assume the corners found by `trail_blaze` are the final corners.
    *   *Required*: After finding the rough L-finder, `libdmtx` explicitly scans the Top and Right edges (Timing Pattern) to refine the `p11` (opposite corner) location. Our current implementation just estimates `p11` based on a parallelogram assumption, which fails under perspective distortion.

4.  **Transform Updates (`dmtxRegionUpdateXfrms`)**:
    *   *Current*: We call `update_corners` once.
    *   *Required*: The C library iteratively updates the transformation matrix as it refines the edges (Left, Bottom, Top, Right).

**Summary**: The core decoding loop (RS, placement, basic sampling) works. The computer vision part (precise finding of the 4 corners) is the weak link. Implementing the Hough transform logic is the single most important next step.
