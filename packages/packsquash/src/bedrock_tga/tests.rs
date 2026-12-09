use super::*;

fn header(image_type: u8, bits: u8, descriptor: u8, width: u16, height: u16) -> Vec<u8> {
	let mut header = vec![0, 0, image_type, 0, 0, 0, 0, 0, 0, 0, 0, 0];

	header.extend(width.to_le_bytes());
	header.extend(height.to_le_bytes());
	header.extend([bits, descriptor]);
	header
}

#[test]
fn uncompressed_32_bit_files_are_decoded_bottom_row_first() {
	let mut tga = header(2, 32, 8, 2, 2);

	tga.extend([3, 2, 1, 255, 6, 5, 4, 128]);
	tga.extend([9, 8, 7, 0, 12, 11, 10, 255]);

	let image = decode(&tga).unwrap();

	assert_eq!((image.width, image.height), (2, 2));
	assert_eq!(
		image.rgba,
		[7, 8, 9, 0, 10, 11, 12, 255, 1, 2, 3, 255, 4, 5, 6, 128]
	);
}

#[test]
fn top_left_origin_keeps_the_row_order() {
	let mut tga = header(2, 24, 0x20, 1, 2);

	tga.extend([3, 2, 1, 6, 5, 4]);

	assert_eq!(decode(&tga).unwrap().rgba, [1, 2, 3, 255, 4, 5, 6, 255]);
}

#[test]
fn run_length_encoded_and_gray_files_are_decoded() {
	let mut rle = header(10, 24, 0x20, 3, 1);

	rle.extend([0x81, 3, 2, 1, 0, 9, 8, 7]);

	assert_eq!(
		decode(&rle).unwrap().rgba,
		[1, 2, 3, 255, 1, 2, 3, 255, 7, 8, 9, 255]
	);

	let mut gray = header(3, 8, 0x20, 2, 1);

	gray.extend([10, 20]);

	assert_eq!(
		decode(&gray).unwrap().rgba,
		[10, 10, 10, 255, 20, 20, 20, 255]
	);
}

#[test]
fn files_that_are_not_understood_for_sure_are_left_alone() {
	let mut short = header(2, 32, 8, 2, 2);
	short.extend([0; 15]);

	let mut mapped = header(1, 8, 0, 1, 1);
	mapped.extend([0]);

	let mut mirrored = header(2, 24, 0x10, 1, 1);
	mirrored.extend([0, 0, 0]);

	let mut sixteen_bit = header(2, 16, 1, 1, 1);
	sixteen_bit.extend([0, 0]);

	let mut broken_run = header(10, 24, 0x20, 4, 1);
	broken_run.extend([0x81, 1, 2, 3]);

	for tga in [short, mapped, mirrored, sixteen_bit, broken_run, vec![0; 5]] {
		assert!(decode(&tga).is_none());
	}
}

#[test]
fn converted_files_are_png_files_with_the_same_pixels() {
	let mut tga = header(2, 32, 0x28, 3, 3);

	for index in 0..9_u8 {
		tga.extend([index * 20, index * 10, index, 200 + index]);
	}

	let png = to_png(&tga, 1).unwrap();
	let mut reader = spng::Decoder::new(&*png)
		.with_output_format(spng::Format::Rgba8)
		.read_info()
		.unwrap();
	let mut pixels = vec![0; reader.output_buffer_size()];

	reader.next_frame(&mut pixels).unwrap();

	assert_eq!(pixels, decode(&tga).unwrap().rgba);
}
