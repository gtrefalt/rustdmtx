use clap::Parser;
use dmtx::encode::Encoder;
use dmtx::types::SymbolSize;
use image::{Rgb, RgbImage};
use std::io::{self, Read};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input file (default: stdin)
    input: Option<PathBuf>,

    /// Output file
    #[arg(short, long)]
    output: PathBuf,

    /// Symbol size (e.g., "10x10", "12x12", "auto")
    /// For MVP, supports "auto" or specific square sizes.
    #[arg(short, long, default_value = "auto")]
    size: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Read input
    let mut data = Vec::new();
    if let Some(path) = args.input {
        let mut file = std::fs::File::open(path)?;
        file.read_to_end(&mut data)?;
    } else {
        io::stdin().read_to_end(&mut data)?;
    }

    // Configure Encoder
    let mut encoder = Encoder::new();
    // TODO: Parse size string to SymbolSize
    encoder.size_idx_request = SymbolSize::SquareAuto;

    // Encode
    encoder.encode(&data).map_err(|_| "Encoding failed")?;

    if let Some(msg) = &encoder.message {
        println!("Encoded Message:");
        println!("  Size: {:?}", msg.array.len());
    }

    // Save Output
    if let Some(dmtx_img) = encoder.image {
        println!("Image size: {}x{}", dmtx_img.width, dmtx_img.height);
        let mut img_buf = RgbImage::new(dmtx_img.width as u32, dmtx_img.height as u32);

        for y in 0..dmtx_img.height {
            for x in 0..dmtx_img.width {
                // dmtx_img internal buffer is RGB24
                // We can access directly or use get_pixel_value
                let r = dmtx_img.get_pixel_value(x, y, 0).unwrap();
                let g = dmtx_img.get_pixel_value(x, y, 1).unwrap();
                let b = dmtx_img.get_pixel_value(x, y, 2).unwrap();

                // Map Logical Y (0=Bottom) to PNG Y (0=Top)
                // We want Logical Y=0 to correspond to PNG Y=Height-1
                let png_y = (dmtx_img.height - 1 - y) as u32;
                img_buf.put_pixel(x as u32, png_y, Rgb([r, g, b]));
            }
        }

        img_buf.save(&args.output)?;
        println!("Saved to {:?}", args.output);
    }

    Ok(())
}
