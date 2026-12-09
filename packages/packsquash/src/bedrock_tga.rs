use oxipng::{BitDepth, ColorType, Options, RawImage};

#[cfg(test)]
mod tests;

struct Image {
	width: usize,
	height: usize,
	rgba: Vec<u8>
}

fn decode(data: &[u8]) -> Option<Image> {
	let header = data.get(..18)?;
	let id_length = usize::from(header[0]);
	let color_map_type = header[1];
	let image_type = header[2];
	let width = usize::from(u16::from_le_bytes([header[12], header[13]]));
	let height = usize::from(u16::from_le_bytes([header[14], header[15]]));
	let bits = header[16];
	let descriptor = header[17];
	let alpha_bits = descriptor & 0x0f;
	let top_first = descriptor & 0x20 != 0;

	if color_map_type != 0 || width == 0 || height == 0 || descriptor & 0x10 != 0 {
		return None;
	}

	let bytes_per_pixel = match (image_type & 0x07, bits, alpha_bits) {
		(2, 24, 0) => 3,
		(2, 32, 8) => 4,
		(3, 8, 0) => 1,
		_ => return None
	};
	let rle = match image_type {
		2 | 3 => false,
		10 | 11 => true,
		_ => return None
	};

	let mut source = data.get(18 + id_length..)?;
	let pixels = width * height;
	let mut raw = Vec::with_capacity(pixels * bytes_per_pixel);

	if rle {
		while raw.len() < pixels * bytes_per_pixel {
			let (&packet, rest) = source.split_first()?;
			let count = usize::from(packet & 0x7f) + 1;

			if packet & 0x80 != 0 {
				let pixel = rest.get(..bytes_per_pixel)?;

				for _ in 0..count {
					raw.extend_from_slice(pixel);
				}

				source = &rest[bytes_per_pixel..];
			} else {
				raw.extend_from_slice(rest.get(..count * bytes_per_pixel)?);
				source = &rest[count * bytes_per_pixel..];
			}
		}

		if raw.len() != pixels * bytes_per_pixel {
			return None;
		}
	} else {
		raw.extend_from_slice(source.get(..pixels * bytes_per_pixel)?);
	}

	let mut rgba = Vec::with_capacity(pixels * 4);

	for row in 0..height {
		let source_row = if top_first { row } else { height - 1 - row };
		let line = &raw[source_row * width * bytes_per_pixel..][..width * bytes_per_pixel];

		for pixel in line.chunks_exact(bytes_per_pixel) {
			match bytes_per_pixel {
				1 => rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], 255]),
				3 => rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], 255]),
				_ => rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]])
			}
		}
	}

	Some(Image {
		width,
		height,
		rgba
	})
}

pub(crate) fn to_png(data: &[u8], oxipng_preset: u8) -> Option<Vec<u8>> {
	let image = decode(data)?;

	RawImage::new(
		u32::try_from(image.width).ok()?,
		u32::try_from(image.height).ok()?,
		ColorType::RGBA,
		BitDepth::Eight,
		image.rgba
	)
	.ok()?
	.create_optimized_png(&Options::from_preset(oxipng_preset))
	.ok()
}
