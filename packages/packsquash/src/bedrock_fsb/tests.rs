use super::*;

const POP: &[u8] = include_bytes!("pop.fsb");

fn wav_samples(wav: &[u8]) -> Vec<i16> {
	wav[44..]
		.as_chunks::<2>()
		.0
		.iter()
		.map(|bytes| i16::from_le_bytes(*bytes))
		.collect()
}

fn pcm_bank(version: u32, mode: u32, samples: &[i16], channels: u64) -> Vec<u8> {
	let header_size = if version == 0 { 0x40 } else { 0x3c };
	let sample_header =
		(8_u64 << 1) | ((channels - 1) << 5) | ((samples.len() as u64 / channels) << 34);
	let mut bank = b"FSB5".to_vec();

	for value in [version, 1, 8, 0, samples.len() as u32 * 2, mode] {
		bank.extend_from_slice(&value.to_le_bytes());
	}

	bank.resize(header_size, 0);
	bank.extend_from_slice(&sample_header.to_le_bytes());
	for sample in samples {
		bank.extend_from_slice(&sample.to_le_bytes());
	}

	bank
}

#[test]
fn fadpcm_sound_banks_are_decoded_like_the_reference_decoder() {
	let wav = to_wav(POP).unwrap();
	let samples = wav_samples(&wav);

	assert_eq!(&wav[..4], b"RIFF");
	assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 37035);
	assert_eq!(u16::from_le_bytes(wav[22..24].try_into().unwrap()), 1);
	assert_eq!(samples.len(), 6656);
	assert_eq!(samples[..8], [512, 408, 829, 646, 999, 758, 38, -36]);
}

#[test]
fn pcm16_sound_banks_are_wrapped_in_a_wav_file() {
	for version in [0, 1] {
		let wav = to_wav(&pcm_bank(version, 2, &[1, -2, 3, -4], 2)).unwrap();

		assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 44100);
		assert_eq!(u16::from_le_bytes(wav[22..24].try_into().unwrap()), 2);
		assert_eq!(wav_samples(&wav), [1, -2, 3, -4]);
	}
}

#[test]
fn unsupported_or_broken_sound_banks_are_refused() {
	assert!(to_wav(&POP[..POP.len() / 2]).is_none());
	assert!(to_wav(b"FSB4").is_none());
	assert!(to_wav(&pcm_bank(1, 11, &[1, 2], 1)).is_none());

	let mut several = POP.to_vec();
	several[8] = 2;
	assert!(to_wav(&several).is_none());

	let mut surround = POP.to_vec();
	surround[0x3c] |= 3 << 5;
	assert!(to_wav(&surround).is_none());
}
