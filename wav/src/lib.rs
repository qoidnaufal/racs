use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct WavHeader {
    pub riff_id: [u8; 4],
    pub chunk_size: u32,
    pub wave_id: [u8; 4],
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
    Io(std::io::Error),
    BufferSize(usize),
    MissingRIFF,
    MissingWAVE,
    MissingFMT,
    FMTtooSmall(u32),
    AudioFormat,
    BitsPerSample(u16),
}

impl std::fmt::Display for WavError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WavError::Io(e) => write!(f, "IO Error: {:?}", e.kind()),
            WavError::MissingRIFF => write!(f, "Missing RIFF identifier"),
            WavError::MissingWAVE => write!(f, "Missing WAVE identifier"),
            WavError::MissingFMT => write!(f, "Missing 'fmt ' chunk"),
            WavError::FMTtooSmall(fmt_size) => write!(f, "Size of 'fmt ' chunk too small: {fmt_size}"),
            WavError::AudioFormat => write!(f, "Unsupported audio format (only PCM supported)"),
            WavError::BitsPerSample(bits_per_sample) => write!(f, "Unsupported bits per sample: {bits_per_sample}"),
            WavError::BufferSize(n) => write!(f, "Buffer size of [{n}] is too small!"),
        }
    }
}

impl std::error::Error for WavError {}

impl From<std::io::Error> for WavError {
    fn from(e: std::io::Error) -> Self {
        WavError::Io(e)
    }
}

fn read_bytes<R: Read, const N: usize>(r: &mut R) -> Result<[u8; N], WavError> {
    let mut buf = [0u8; N];
    r.read_exact(&mut buf)?;
    Ok(buf)
}

fn read_u16_le<R: Read>(r: &mut R) -> Result<u16, WavError> {
    Ok(u16::from_le_bytes(read_bytes::<_, 2>(r)?))
}

fn read_u32_le<R: Read>(r: &mut R) -> Result<u32, WavError> {
    Ok(u32::from_le_bytes(read_bytes::<_, 4>(r)?))
}

fn read_header<R: Read>(r: &mut R) -> Result<WavHeader, WavError> {
    let riff_id = read_bytes::<_, 4>(r)?;
    if &riff_id != b"RIFF" { return Err(WavError::MissingRIFF) }

    let chunk_size = read_u32_le(r)?;
    let wave_id = read_bytes::<_, 4>(r)?;
    if &wave_id != b"WAVE" { return Err(WavError::MissingWAVE) }

    let fmt_id = read_bytes::<_, 4>(r)?;
    if &fmt_id != b"fmt " { return Err(WavError::MissingFMT) }
    let fmt_size = read_u32_le(r)?;
    if fmt_size < 16 { return Err(WavError::FMTtooSmall(fmt_size)) }

    let audio_format = read_u16_le(r)?;
    if audio_format != 1 { return Err(WavError::AudioFormat) }

    let num_channels = read_u16_le(r)?;
    let sample_rate = read_u32_le(r)?;
    let byte_rate = read_u32_le(r)?;
    let block_align = read_u16_le(r)?;
    let bits_per_sample = read_u16_le(r)?;

    if fmt_size > 16 {
        let extra = fmt_size - 16;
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
        let seek_size = chunk_size + (chunk_size % 2);
        r.seek(SeekFrom::Current(seek_size as i64))?;
    }
}

fn decode_sample(raw: &[u8], bits_per_sample: u16) -> Result<f64, WavError> {
    match bits_per_sample {
        // 0x4060000000000000;
        8 => Ok((raw[0] as f64 - 128.0) / 128.0),
        16 => {
            let val = i16::from_le_bytes([raw[0], raw[1]]);
            // 0x40E0000000000000;
            Ok(val as f64 / 32768.0)
        }
        24 => {
            let val = (raw[0] as i32) | ((raw[1] as i32) << 8) | ((raw[2] as i32) << 16);
            let val = if val & 0x800000 != 0 {
                val | !0xFFFFFF_u32 as i32
            } else {
                val
            };
            // 0x4160000000000000;
            Ok(val as f64 / 8_388_608.0)
        }
        32 => {
            let val = i32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
            // 0x41E0000000000000
            Ok(val as f64 / 2_147_483_648.0)
        }
        _ => Err(WavError::BitsPerSample(bits_per_sample)),
    }
}

fn encode_sample(sample: f64, bits_per_sample: u16, out: &mut [u8]) -> Result<(), WavError> {
    let sample = sample.clamp(-1.0, 1.0);
    match bits_per_sample {
        8 => out[0] = (sample * 127.5 + 127.5) as u8,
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
        _ => return Err(WavError::BitsPerSample(bits_per_sample))
    }
    Ok(())
}

fn write_header<W: Write>(w: &mut W, header: &WavHeader, data_size: usize) -> Result<(), WavError> {
    let fmt_size = 16;
    let chunk_size = 4 + 8 + fmt_size + 8 + data_size as u32;

    w.write_all(&header.riff_id)?;
    w.write_all(&chunk_size.to_le_bytes())?;
    w.write_all(&header.wave_id)?;
    w.write_all(&header.fmt_id)?;
    w.write_all(&fmt_size.to_le_bytes())?;
    w.write_all(&header.audio_format.to_le_bytes())?;
    w.write_all(&header.num_channels.to_le_bytes())?;
    w.write_all(&header.sample_rate.to_le_bytes())?;
    w.write_all(&header.byte_rate.to_le_bytes())?;
    w.write_all(&header.block_align.to_le_bytes())?;
    w.write_all(&header.bits_per_sample.to_le_bytes())?;
    Ok(())
}

pub struct Wav {
    header: WavHeader,
    data: Vec<f64>,
}

pub fn open_wav_file(input_path: impl AsRef<Path>) -> Result<Wav, WavError> {
    let input_file = File::open(input_path)?;
    let mut reader = BufReader::new(input_file);

    let header = read_header(&mut reader)?;
    let data_size = find_data_chunk(&mut reader)?;
 
    let mut raw_data = vec![0u8; data_size as usize];
    reader.read_exact(&mut raw_data)?;

    let bytes_per_sample = (header.bits_per_sample / 8) as usize;
    let num_samples = data_size as usize / bytes_per_sample;
    let mut data = vec![0f64; num_samples];

    for i in 0..num_samples {
        let offset = i * bytes_per_sample;
        let sample_bytes = &raw_data[offset..offset + bytes_per_sample];
        data[i] = decode_sample(sample_bytes, header.bits_per_sample)?;
    }

    Ok(Wav { header, data })
}

pub fn process_wav_file(
    input_path: impl AsRef<Path>,
    output_path: impl AsRef<Path>,
    mut processor: impl FnMut(f64, f64) -> f64,
) -> Result<usize, WavError> {
    let wav = open_wav_file(input_path)?;
    let num_samples = wav.data.len();
    let ns = 100.0 / num_samples as f64;
    let mut buffer = vec![0f64; num_samples];

    for i in 0..num_samples {
        let pct = i as f64 * ns;
        buffer[i] = processor(wav.data[i], pct);
    }

    let bytes_per_sample = (wav.header.bits_per_sample / 8) as usize;
    let data_size = num_samples * bytes_per_sample;
    let mut processed = vec![0u8; data_size];

    for i in 0..num_samples {
        let start = i * bytes_per_sample;
        let end = start + bytes_per_sample;
        encode_sample(buffer[i], wav.header.bits_per_sample, &mut processed[start..end])?;
    }

    write_into_file(output_path, &wav.header, data_size, &processed)?;

    Ok(num_samples)
}

pub fn test_wav_file(
    input_path: impl AsRef<Path>,
    mut processor: impl FnMut(f64, f64),
) -> Result<usize, WavError> {
    let samples = &open_wav_file(input_path)?.data;
    let num_samples = samples.len();
    let pct_factor = 100.0 / num_samples as f64;
    for i in 0..num_samples { processor(samples[i], i as f64 * pct_factor) }
    Ok(num_samples)
}

fn write_into_file(
    output_path: impl AsRef<Path>,
    header: &WavHeader,
    data_size: usize,
    processed: &[u8],
) -> Result<(), WavError> {
    let output_file = File::create(output_path)?;
    let mut writer = BufWriter::new(output_file);

    write_header(&mut writer, header, data_size)?;
    writer.write_all(b"data")?;
    writer.write_all(&(data_size as u32).to_le_bytes())?;
    writer.write_all(processed)?;

    Ok(())
}

pub struct WavStreamer {
    reader: BufReader<File>,
    header: WavHeader,
    bytes_per_sample: usize,
    data_size: u32,
    aligned_buffer_size: usize,
    pct_factor: f64,
    num_samples: usize,
}

pub fn streamer(input_path: impl AsRef<Path>, buffer_size: usize) -> Result<WavStreamer, WavError> {
    let input_file = File::open(input_path)?;
    let mut reader = BufReader::new(input_file);

    let header = read_header(&mut reader)?;
    let data_size = find_data_chunk(&mut reader)?;

    let bytes_per_sample = (header.bits_per_sample / 8) as usize;
    let num_samples = data_size as usize / bytes_per_sample;
    let pct_factor = 100.0 / num_samples as f64;

    let aligned_buffer_size = buffer_size - (buffer_size % bytes_per_sample);
    if aligned_buffer_size == 0 { return Err(WavError::BufferSize(aligned_buffer_size)) }

    Ok(WavStreamer {
        reader,
        header,
        bytes_per_sample,
        data_size,
        aligned_buffer_size,
        pct_factor,
        num_samples,
    })
}

impl WavStreamer {
    pub fn run(&mut self, mut processor: impl FnMut(f64, f64)) -> Result<usize, WavError> {
        let mut buffer = vec![0u8; self.aligned_buffer_size];
        let mut bytes_remaining = self.data_size;
        let mut current_sample = 0;

        while bytes_remaining > 0 {
            let to_read = (self.aligned_buffer_size as u32).min(bytes_remaining) as usize;
            self.reader.read_exact(&mut buffer[..to_read])?;
            bytes_remaining -= to_read as u32;

            let samples_in_chunk = to_read / self.bytes_per_sample;

            for i in 0..samples_in_chunk {
                let start = i * self.bytes_per_sample;
                let end = start + self.bytes_per_sample;
                let sample_bytes = &buffer[start..end];
                let sample = decode_sample(sample_bytes, self.header.bits_per_sample)?;
                let pct = current_sample as f64 * self.pct_factor;
                processor(sample, pct);
                current_sample += 1;
            }
        }

        Ok(self.num_samples)
    }

    pub fn process(
        &mut self,
        output_path: impl AsRef<Path>,
        mut processor: impl FnMut(f64, f64) -> f64
    ) -> Result<usize, WavError> {
        let mut i_buffer = vec![0u8; self.aligned_buffer_size];
        let mut o_buffer = vec![0u8; self.aligned_buffer_size];

        let mut bytes_remaining = self.data_size;
        let mut current_sample = 0;

        let output_file = File::create(output_path)?;
        let mut writer = BufWriter::new(output_file);
        write_header(&mut writer, &self.header, self.data_size as usize)?;
        writer.write_all(b"data")?;
        writer.write_all(&self.data_size.to_le_bytes())?;

        while bytes_remaining > 0 {
            let to_read = (self.aligned_buffer_size as u32).min(bytes_remaining) as usize;
            self.reader.read_exact(&mut i_buffer[..to_read])?;
            bytes_remaining -= to_read as u32;

            let samples_in_chunk = to_read / self.bytes_per_sample;

            for i in 0..samples_in_chunk {
                let start = i * self.bytes_per_sample;
                let end = start + self.bytes_per_sample;
                let sample_bytes = &i_buffer[start..end];
                let sample = decode_sample(sample_bytes, self.header.bits_per_sample)?;
                let pct = current_sample as f64 * self.pct_factor;
                let p = processor(sample, pct);

                encode_sample(p, self.header.bits_per_sample, &mut o_buffer[start..end])?;
                current_sample += 1;
            }

            writer.write_all(&o_buffer[..to_read])?;
        }

        Ok(self.num_samples)
    }
}
