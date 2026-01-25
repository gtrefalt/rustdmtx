use clap::Parser;
use dmtx::decode::Decoder;
use dmtx::image::{Image, ImagePacking};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input file
    #[arg(short, long)]
    input: Option<PathBuf>,

    /// Timeout in seconds
    #[arg(short, long)]
    timeout: Option<u64>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let img_path = args.input.ok_or("Input file required")?;
    let img_buf = image::open(&img_path)?;

    let width = img_buf.width() as usize;
    let height = img_buf.height() as usize;

    // Convert to RGB24
    let rgb = img_buf.to_rgb8();
    let data = rgb.into_raw();

    let dmtx_img = Image::from_data(width, height, ImagePacking::Rgb24bpp, data)
        .map_err(|_| "Failed to create dmtx image")?;

    let mut decoder = Decoder::new(dmtx_img);

    // Scan
    let timeout = args
        .timeout
        .map(|t| dmtx::types::DmtxTime::now().add_msec((t * 1000) as i64));

    // For MVP, get_next_region assumes we find something.
    // Since full detection isn't implemented, this will likely return None or loop.
    // We added a "visited" check so it won't infinite loop on the same pixel.

    if let Some(mut region) = decoder.get_next_region(timeout) {
        println!("Found region: {:?}", region);

        if let Some(msg) = decoder.decode_matrix_region(&mut region) {
            match std::str::from_utf8(&msg.output) {
                Ok(s) => println!("Decoded message: {}", s),
                Err(_) => println!("Decoded message (bytes): {:?}", msg.output),
            }
        } else {
            println!("Failed to decode message from region");
        }
    } else {
        println!("No barcode found (Detection logic is partial)");
    }

    Ok(())
}
