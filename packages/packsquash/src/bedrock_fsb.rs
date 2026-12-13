#[cfg(test)]
mod tests;

const FADPCM_FRAME_SIZE: usize = 0x8c;
const FADPCM_FRAME_SAMPLES: usize = 256;
const FADPCM_COEFFICIENTS: [(i32, i32); 8] = [
	(0, 0),
	(60, 0),
	(122, 60),
	(115, 52),
	(98, 55),
	(0, 0),
	(0, 0),
	(0, 0)
];
const FREQUENCIES: [u32; 10] = [
	0, 8000, 11000, 11025, 16000, 22050, 24000, 32000, 44100, 48000
];

fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
	Some(u32::from_le_bytes(
		data.get(offset..offset.checked_add(4)?)?.try_into().ok()?
	))
}

fn decode_fadpcm_frame(frame: &[u8], samples: &mut Vec<i16>) {
	let coefficients = u32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
	let shifts = u32::from_le_bytes([frame[4], frame[5], frame[6], frame[7]]);
	let mut history1 = i32::from(i16::from_le_bytes([frame[8], frame[9]]));
	let mut history2 = i32::from(i16::from_le_bytes([frame[10], frame[11]]));

	for block in 0..8 {
		let (coefficient1, coefficient2) =
			FADPCM_COEFFICIENTS[((coefficients >> (block * 4)) & 7) as usize];
		let shift = 22 - ((shifts >> (block * 4)) & 0xf);

		for word in 0..4 {
			let offset = 0x0c + 0x10 * block + 4 * word;
			let nibbles = u32::from_le_bytes([
				frame[offset],
				frame[offset + 1],
				frame[offset + 2],
				frame[offset + 3]
			]);

			for nibble in 0..8 {
				let residual = (((nibbles >> (nibble * 4)) & 0xf) << 28) as i32 >> shift;
				let sample = ((residual + coefficient1 * history1 - coefficient2 * history2) >> 6)
					.clamp(i32::from(i16::MIN), i32::from(i16::MAX));

				history2 = history1;
				history1 = sample;
				samples.push(sample as i16);
			}
		}
	}
}

/// Decodes a FSB5 sound bank with one FADPCM or 16 bit PCM sound of up to 2 channels to a WAV file.
pub(crate) fn to_wav(data: &[u8]) -> Option<Vec<u8>> {
	if data.get(..4)? != b"FSB5" {
		return None;
	}

	let header_size = match read_u32(data, 4)? {
		0 => 0x40,
		1 => 0x3c,
		_ => return None
	};

	if read_u32(data, 8)? != 1 {
		return None;
	}

	let sample_header_size = read_u32(data, 12)? as usize;
	let name_table_size = read_u32(data, 16)? as usize;
	let data_size = read_u32(data, 20)? as usize;
	let mode = read_u32(data, 24)?;
	let sample_header = u64::from_le_bytes(data.get(header_size..header_size + 8)?.try_into().ok()?);

	let mut frequency = FREQUENCIES
		.get(((sample_header >> 1) & 0xf) as usize)
		.copied()?;
	let channels = ((sample_header >> 5) & 3) as usize + 1;
	let data_offset = ((sample_header >> 7) & 0x07ff_ffff) as usize * 16;
	let samples = (sample_header >> 34) as usize;

	let mut has_chunk = sample_header & 1 == 1;
	let mut chunk_offset = header_size + 8;

	while has_chunk {
		let chunk = read_u32(data, chunk_offset)?;
		let size = ((chunk >> 1) & 0x00ff_ffff) as usize;

		if chunk >> 25 == 2 && size == 4 {
			frequency = read_u32(data, chunk_offset + 4)?;
		}

		has_chunk = chunk & 1 == 1;
		chunk_offset = chunk_offset.checked_add(4 + size)?;
	}

	if frequency == 0 || channels > 2 || samples == 0 {
		return None;
	}

	let data_start = header_size
		.checked_add(sample_header_size)?
		.checked_add(name_table_size)?;
	let sound = data.get(data_start.checked_add(data_offset)?..data_start.checked_add(data_size)?)?;

	let mut pcm = Vec::with_capacity(samples * channels);

	match mode {
		2 => {
			pcm.extend(
				sound
					.get(..samples * channels * 2)?
					.as_chunks::<2>()
					.0
					.iter()
					.map(|bytes| i16::from_le_bytes(*bytes))
			);
		}
		16 => {
			let frames = samples.div_ceil(FADPCM_FRAME_SAMPLES);
			let mut decoded = vec![Vec::with_capacity(frames * FADPCM_FRAME_SAMPLES); channels];

			for frame in 0..frames {
				for (channel, decoded) in decoded.iter_mut().enumerate() {
					let start = (frame * channels + channel) * FADPCM_FRAME_SIZE;

					decode_fadpcm_frame(sound.get(start..start + FADPCM_FRAME_SIZE)?, decoded);
				}
			}

			for sample in 0..samples {
				for decoded in &decoded {
					pcm.push(decoded[sample]);
				}
			}
		}
		_ => return None
	}

	let pcm_size = u32::try_from(pcm.len() * 2).ok()?;
	let mut wav = Vec::with_capacity(44 + pcm.len() * 2);

	wav.extend_from_slice(b"RIFF");
	wav.extend_from_slice(&(36 + pcm_size).to_le_bytes());
	wav.extend_from_slice(b"WAVEfmt ");
	wav.extend_from_slice(&16_u32.to_le_bytes());
	wav.extend_from_slice(&1_u16.to_le_bytes());
	wav.extend_from_slice(&(channels as u16).to_le_bytes());
	wav.extend_from_slice(&frequency.to_le_bytes());
	wav.extend_from_slice(&(frequency * channels as u32 * 2).to_le_bytes());
	wav.extend_from_slice(&(channels as u16 * 2).to_le_bytes());
	wav.extend_from_slice(&16_u16.to_le_bytes());
	wav.extend_from_slice(b"data");
	wav.extend_from_slice(&pcm_size.to_le_bytes());

	for sample in pcm {
		wav.extend_from_slice(&sample.to_le_bytes());
	}

	Some(wav)
}
