use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

const HEADER_BYTES: u64 = 44;
const MAX_DATA_BYTES: u64 = (u32::MAX as u64) - 36;

pub struct CrashSafeWavWriter {
    writer: BufWriter<File>,
    channels: u16,
    data_bytes: u64,
}

impl CrashSafeWavWriter {
    pub fn create(path: &Path, rate: u32, channels: u16) -> io::Result<Self> {
        let file = OpenOptions::new().create(true).write(true).truncate(true).open(path)?;
        let mut writer = BufWriter::with_capacity(32 * 1024, file);
        let header = wav_header(rate, channels, 0);
        writer.write_all(&header)?;
        writer.flush()?;
        Ok(Self { writer, channels, data_bytes: 0 })
    }

    pub fn write_f32(&mut self, samples: &[f32]) -> io::Result<u64> {
        if samples.is_empty() || self.data_bytes >= MAX_DATA_BYTES {
            return Ok(self.data_bytes);
        }
        let max_samples = ((MAX_DATA_BYTES - self.data_bytes) / 2) as usize;
        let slice = &samples[..samples.len().min(max_samples)];
        let mut bytes = [0u8; 4096];
        let mut offset = 0;
        while offset < slice.len() {
            let chunk = (slice.len() - offset).min(bytes.len() / 2);
            for i in 0..chunk {
                let s = (slice[offset + i].clamp(-1.0, 1.0) * 32767.0).round() as i16;
                let le = s.to_le_bytes();
                bytes[i * 2] = le[0];
                bytes[i * 2 + 1] = le[1];
            }
            self.writer.write_all(&bytes[..chunk * 2])?;
            self.data_bytes += (chunk * 2) as u64;
            offset += chunk;
        }
        Ok(self.data_bytes)
    }

    pub fn checkpoint(&mut self) -> io::Result<()> {
        self.writer.flush()?;
        let data = self.data_bytes.min(MAX_DATA_BYTES) as u32;
        let riff = data.saturating_add(36);
        let file = self.writer.get_mut();
        file.seek(SeekFrom::Start(4))?;
        file.write_all(&riff.to_le_bytes())?;
        file.seek(SeekFrom::Start(40))?;
        file.write_all(&data.to_le_bytes())?;
        file.flush()?;
        file.seek(SeekFrom::End(0))?;
        Ok(())
    }

    pub fn finalize(mut self) -> io::Result<u64> {
        self.checkpoint()?;
        Ok(HEADER_BYTES + self.data_bytes)
    }

    pub fn total_bytes(&self) -> u64 {
        HEADER_BYTES + self.data_bytes
    }

    pub fn channels(&self) -> u16 {
        self.channels
    }
}

fn wav_header(rate: u32, channels: u16, data_bytes: u32) -> [u8; 44] {
    let bits_per_sample: u16 = 16;
    let block_align = channels.saturating_mul(bits_per_sample / 8);
    let byte_rate = rate.saturating_mul(u32::from(block_align));
    let riff_size = data_bytes.saturating_add(36);
    let mut header = [0u8; 44];
    header[0..4].copy_from_slice(b"RIFF");
    header[4..8].copy_from_slice(&riff_size.to_le_bytes());
    header[8..12].copy_from_slice(b"WAVE");
    header[12..16].copy_from_slice(b"fmt ");
    header[16..20].copy_from_slice(&16u32.to_le_bytes());
    header[20..22].copy_from_slice(&1u16.to_le_bytes());
    header[22..24].copy_from_slice(&channels.to_le_bytes());
    header[24..28].copy_from_slice(&rate.to_le_bytes());
    header[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    header[32..34].copy_from_slice(&block_align.to_le_bytes());
    header[34..36].copy_from_slice(&bits_per_sample.to_le_bytes());
    header[36..40].copy_from_slice(b"data");
    header[40..44].copy_from_slice(&data_bytes.to_le_bytes());
    header
}

pub fn read_wav_duration_ms(path: &Path) -> Option<u64> {
    let mut file = File::open(path).ok()?;
    let mut header = [0u8; 44];
    file.read_exact(&mut header).ok()?;
    if &header[0..4] != b"RIFF" || &header[8..12] != b"WAVE" {
        return None;
    }
    let byte_rate = u32::from_le_bytes(header[28..32].try_into().ok()?);
    let data_bytes = u32::from_le_bytes(header[40..44].try_into().ok()?);
    if byte_rate == 0 {
        return None;
    }
    let actual_data = if data_bytes > 0 {
        u64::from(data_bytes)
    } else {
        file.metadata().ok()?.len().saturating_sub(HEADER_BYTES)
    };
    Some((actual_data * 1000) / u64::from(byte_rate))
}
