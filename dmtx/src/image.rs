use crate::types::DmtxPassFail;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImagePacking {
    Custom = 100,
    K1bpp = 200,
    K8bpp = 300,
    Rgb16bpp = 400,
    Rgb24bpp = 500,
    Rgbx32bpp = 600,
}

#[derive(Debug, Clone)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixel_packing: ImagePacking,
    pub bits_per_pixel: usize,
    pub bytes_per_pixel: usize,
    pub row_pad_bytes: usize,
    pub row_size_bytes: usize,
    pub image_flip: bool, // true means FlipY (bottom-to-top)
    pub data: Vec<u8>,
}

impl Image {
    pub fn new(width: usize, height: usize, pack: ImagePacking) -> Self {
        let (bits_per_pixel, bytes_per_pixel) = match pack {
            ImagePacking::K8bpp => (8, 1),
            ImagePacking::Rgb24bpp => (24, 3),
            ImagePacking::Rgbx32bpp => (32, 4),
            _ => (24, 3), // Default or error
        };

        let row_pad_bytes = 0;
        let row_size_bytes = width * bytes_per_pixel + row_pad_bytes;
        let data = vec![0; row_size_bytes * height];

        Self {
            width,
            height,
            pixel_packing: pack,
            bits_per_pixel,
            bytes_per_pixel,
            row_pad_bytes,
            row_size_bytes,
            image_flip: false,
            data,
        }
    }

    pub fn from_data(
        width: usize,
        height: usize,
        pack: ImagePacking,
        data: Vec<u8>,
    ) -> Result<Self, ()> {
        let (bits_per_pixel, bytes_per_pixel) = match pack {
            ImagePacking::K8bpp => (8, 1),
            ImagePacking::Rgb24bpp => (24, 3),
            ImagePacking::Rgbx32bpp => (32, 4),
            _ => return Err(()), // Unsupported for now
        };

        let row_size_bytes = width * bytes_per_pixel;
        if data.len() < row_size_bytes * height {
            return Err(());
        }

        Ok(Self {
            width,
            height,
            pixel_packing: pack,
            bits_per_pixel,
            bytes_per_pixel,
            row_pad_bytes: 0,
            row_size_bytes,
            image_flip: false,
            data,
        })
    }

    pub fn get_byte_offset(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let y_mapped = if self.image_flip {
            y
        } else {
            self.height - 1 - y
        };

        Some(y_mapped * self.row_size_bytes + x * self.bytes_per_pixel)
    }

    pub fn get_pixel_value(&self, x: usize, y: usize, channel: usize) -> Option<u8> {
        let offset = self.get_byte_offset(x, y)?;
        if offset + channel >= self.data.len() {
            return None;
        }
        Some(self.data[offset + channel])
    }

    pub fn set_pixel_value(
        &mut self,
        x: usize,
        y: usize,
        channel: usize,
        value: u8,
    ) -> DmtxPassFail {
        let offset = self.get_byte_offset(x, y).ok_or(())?;
        if offset + channel >= self.data.len() {
            return Err(());
        }
        self.data[offset + channel] = value;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_creation_and_access() {
        let width = 10;
        let height = 10;
        let mut img = Image::new(width, height, ImagePacking::K8bpp); // Grayscale

        assert_eq!(img.row_size_bytes, 10);

        // Set pixel at (5, 5) to 128
        assert!(img.set_pixel_value(5, 5, 0, 128).is_ok());

        // Read back
        assert_eq!(img.get_pixel_value(5, 5, 0), Some(128));

        // Bounds check
        assert!(img.get_pixel_value(10, 0, 0).is_none());
        assert!(img.get_pixel_value(0, 10, 0).is_none());
    }

    #[test]
    fn test_image_rgb() {
        let width = 2;
        let height = 2;
        let mut img = Image::new(width, height, ImagePacking::Rgb24bpp);

        assert_eq!(img.row_size_bytes, 6); // 2 * 3

        // Set (0,0) to Red
        img.set_pixel_value(0, 0, 0, 255).unwrap(); // R
        img.set_pixel_value(0, 0, 1, 0).unwrap(); // G
        img.set_pixel_value(0, 0, 2, 0).unwrap(); // B

        assert_eq!(img.get_pixel_value(0, 0, 0), Some(255));
        assert_eq!(img.get_pixel_value(0, 0, 1), Some(0));
    }
}
