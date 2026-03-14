use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;
 
#[derive(Debug, Clone)]
pub struct WavHeader {
    // RIFF Chunk
    pub riff_id: [u8; 4],
    pub chunk_size: u32,
    pub wave_id: [u8; 4],
    // Fmt Sub-Chunk
    pub fmt_id: [u8; 4],
    pub fmt_size: u32,
    pub audio_format: u16,
    pub num_channels: u16,
    pub sample_rate: u32,
    pub byte_rate: u32,
    pub block_align: u16,
    pub bits_per_sample: u16,
}
 
#[derive(Debug)]
pub enum WavError {
    Io(io::Error),
    InvalidFormat(String),
}
 
impl std::fmt::Display for WavError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WavError::Io(e) => write!(f, "I/O error: {e}"),
            WavError::InvalidFormat(s) => write!(f, "Invalid WAV format: {s}"),
        }
    }
}
 
impl std::error::Error for WavError {}
 
impl From<io::Error> for WavError {
    fn from(e: io::Error) -> Self {
        WavError::Io(e)
    }
}
 
// Helper: read exactly N bytes
fn read_bytes<R: Read, const N: usize>(r: &mut R) -> io::Result<[u8; N]> {
    let mut buf = [0u8; N];
    r.read_exact(&mut buf)?;
    Ok(buf)
}
 
fn read_u16_le<R: Read>(r: &mut R) -> io::Result<u16> {
    Ok(u16::from_le_bytes(read_bytes::<_, 2>(r)?))
}
 
fn read_u32_le<R: Read>(r: &mut R) -> io::Result<u32> {
    Ok(u32::from_le_bytes(read_bytes::<_, 4>(r)?))
}
 
fn read_header<R: Read>(r: &mut R) -> Result<WavHeader, WavError> {
    let riff_id = read_bytes::<_, 4>(r)?;
    if &riff_id != b"RIFF" {
        return Err(WavError::InvalidFormat("Missing RIFF identifier".into()));
    }
    let chunk_size = read_u32_le(r)?;
    let wave_id = read_bytes::<_, 4>(r)?;
    if &wave_id != b"WAVE" {
        return Err(WavError::InvalidFormat("Missing WAVE identifier".into()));
    }
    let fmt_id = read_bytes::<_, 4>(r)?;
    if &fmt_id != b"fmt " {
        return Err(WavError::InvalidFormat("Missing 'fmt ' chunk".into()));
    }
    let fmt_size = read_u32_le(r)?;
    let audio_format = read_u16_le(r)?;
    if audio_format != 1 {
        return Err(WavError::InvalidFormat(
            "Unsupported audio format (only PCM supported)".into(),
        ));
    }
    let num_channels = read_u16_le(r)?;
    let sample_rate = read_u32_le(r)?;
    let byte_rate = read_u32_le(r)?;
    let block_align = read_u16_le(r)?;
    let bits_per_sample = read_u16_le(r)?;
 
    // Skip any extra bytes in the fmt chunk beyond the standard 16
    if fmt_size > 16 {
        // already read 16 bytes of fmt body
        let extra = fmt_size - 16;
        // just advance the reader
        let mut sink = vec![0u8; extra as usize];
        r.read_exact(&mut sink)?;
    }
 
    Ok(WavHeader {
        riff_id,
        chunk_size,
        wave_id,
        fmt_id,
        fmt_size,
        audio_format,
        num_channels,
        sample_rate,
        byte_rate,
        block_align,
        bits_per_sample,
    })
}
 
fn find_data_chunk<R: Read + Seek>(r: &mut R) -> Result<u32, WavError> {
    loop {
        let chunk_id = read_bytes::<_, 4>(r)?;
        let chunk_size = read_u32_le(r)?;
        if &chunk_id == b"data" {
            return Ok(chunk_size);
        }
        // Skip unknown chunk
        r.seek(SeekFrom::Current(chunk_size as i64))?;
    }
}
 
fn decode_sample(raw: &[u8], bits_per_sample: u16) -> Result<f64, WavError> {
    match bits_per_sample {
        8 => Ok((raw[0] as f64 - 128.0) / 128.0),
        16 => {
            let val = i16::from_le_bytes([raw[0], raw[1]]);
            Ok(val as f64 / 32768.0)
        }
        24 => {
            // Sign-extend 24-bit to 32-bit
            let val = (raw[0] as i32) | ((raw[1] as i32) << 8) | ((raw[2] as i32) << 16);
            // Sign extend from bit 23
            let val = if val & 0x800000 != 0 {
                val | !0xFFFFFF_u32 as i32
            } else {
                val
            };
            Ok(val as f64 / 8_388_608.0)
        }
        32 => {
            let val = i32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
            Ok(val as f64 / 2_147_483_648.0)
        }
        _ => Err(WavError::InvalidFormat(format!(
            "Unsupported bits per sample: {bits_per_sample}"
        ))),
    }
}
 
fn encode_sample(sample: f64, bits_per_sample: u16, out: &mut [u8]) -> Result<(), WavError> {
    // Clamp to [-1.0, 1.0]
    let sample = sample.clamp(-1.0, 1.0);
    match bits_per_sample {
        8 => {
            out[0] = (sample * 127.0 + 128.0) as u8;
        }
        16 => {
            let val = (sample * 32767.0) as i16;
            out[..2].copy_from_slice(&val.to_le_bytes());
        }
        24 => {
            let val = (sample * 8_388_607.0) as i32;
            out[0] = (val & 0xFF) as u8;
            out[1] = ((val >> 8) & 0xFF) as u8;
            out[2] = ((val >> 16) & 0xFF) as u8;
        }
        32 => {
            let val = (sample * 2_147_483_647.0) as i32;
            out[..4].copy_from_slice(&val.to_le_bytes());
        }
        _ => {
            return Err(WavError::InvalidFormat(format!(
                "Unsupported bits per sample: {bits_per_sample}"
            )))
        }
    }
    Ok(())
}
 
fn write_header<W: Write>(w: &mut W, header: &WavHeader) -> io::Result<()> {
    w.write_all(&header.riff_id)?;
    w.write_all(&header.chunk_size.to_le_bytes())?;
    w.write_all(&header.wave_id)?;
    w.write_all(&header.fmt_id)?;
    w.write_all(&header.fmt_size.to_le_bytes())?;
    w.write_all(&header.audio_format.to_le_bytes())?;
    w.write_all(&header.num_channels.to_le_bytes())?;
    w.write_all(&header.sample_rate.to_le_bytes())?;
    w.write_all(&header.byte_rate.to_le_bytes())?;
    w.write_all(&header.block_align.to_le_bytes())?;
    w.write_all(&header.bits_per_sample.to_le_bytes())?;
    Ok(())
}
 
/// Reads a WAV file, applies `processor` to each sample, and writes the result.
///
/// `processor(sample: f64, index: usize) -> f64`
/// where `sample` is in [-1.0, 1.0].
pub fn process_wav_file(
    input_path: impl AsRef<Path>,
    output_path: impl AsRef<Path>,
    mut processor: impl FnMut(f64, f64) -> f64,
) -> Result<(), WavError> {
    // --- Read ---
    let input_file = File::open(input_path)?;
    let mut reader = BufReader::new(input_file);
 
    let header = read_header(&mut reader)?;
    let data_size = find_data_chunk(&mut reader)?;
 
    let mut raw_data = vec![0u8; data_size as usize];
    reader.read_exact(&mut raw_data)?;
 
    // --- Process ---
    let bytes_per_sample = (header.bits_per_sample / 8) as usize;
    let num_samples = data_size as usize / bytes_per_sample;
    let mut processed = vec![0u8; data_size as usize];
 
    for i in 0..num_samples {
        let offset = i * bytes_per_sample;
        let sample_bytes = &raw_data[offset..offset + bytes_per_sample];
 
        let sample = decode_sample(sample_bytes, header.bits_per_sample)?;
        let pct = i as f64 / num_samples as f64 * 100.;
        let result = processor(sample, pct);
        encode_sample(result, header.bits_per_sample, &mut processed[offset..offset + bytes_per_sample])?;
    }
 
    // --- Write ---
    let output_file = File::create(output_path)?;
    let mut writer = BufWriter::new(output_file);
 
    write_header(&mut writer, &header)?;
    writer.write_all(b"data")?;
    writer.write_all(&data_size.to_le_bytes())?;
    writer.write_all(&processed)?;
 
    Ok(())
}

pub fn test_wav_file(
    input_path: impl AsRef<Path>,
    mut processor: impl FnMut(f64, f64),
) -> Result<(), WavError> {
    // --- Read ---
    let input_file = File::open(input_path)?;
    let mut reader = BufReader::new(input_file);
 
    let header = read_header(&mut reader)?;
    let data_size = find_data_chunk(&mut reader)?;
 
    let mut raw_data = vec![0u8; data_size as usize];
    reader.read_exact(&mut raw_data)?;
 
    // --- Process ---
    let bytes_per_sample = (header.bits_per_sample / 8) as usize;
    let num_samples = data_size as usize / bytes_per_sample;
 
    for i in 0..num_samples {
        let offset = i * bytes_per_sample;
        let sample_bytes = &raw_data[offset..offset + bytes_per_sample];
 
        let sample = decode_sample(sample_bytes, header.bits_per_sample)?;
        let pct = i as f64 / num_samples as f64 * 100.;
        processor(sample, pct);
    }
 
    Ok(())
}
