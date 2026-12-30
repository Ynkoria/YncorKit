use crate::media::attributes;
use crate::{Codec, Quality, Result};
use windows::Win32::Media::MediaFoundation::{
    CODECAPI_AVEncCommonMaxBitRate, CODECAPI_AVEncCommonMeanBitRate,
    CODECAPI_AVEncCommonQualityVsSpeed, CODECAPI_AVEncCommonRateControlMode,
    CODECAPI_AVEncMPVGOPSize, CODECAPI_AVEncVideoEncodeQP, CODECAPI_AVEncVideoMaxNumRefFrame,
    IMFAttributes, IMFMediaType, MF_MT_AAC_PAYLOAD_TYPE, MF_MT_AUDIO_AVG_BYTES_PER_SECOND,
    MF_MT_AUDIO_BITS_PER_SAMPLE, MF_MT_AUDIO_BLOCK_ALIGNMENT, MF_MT_AUDIO_NUM_CHANNELS,
    MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_AVG_BITRATE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE,
    MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE, MF_MT_MAX_KEYFRAME_SPACING, MF_MT_MPEG2_PROFILE, MF_MT_PIXEL_ASPECT_RATIO,
    MF_MT_SUBTYPE, MF_MT_TRANSFER_FUNCTION, MF_MT_VIDEO_NOMINAL_RANGE, MF_MT_VIDEO_PRIMARIES,
    MF_MT_YUV_MATRIX, MFAudioFormat_AAC, MFAudioFormat_PCM, MFCreateMediaType, MFMediaType_Audio,
    MFMediaType_Video, MFNominalRange_16_235, MFVideoInterlace_Progressive,
    MFVideoPrimaries_BT709, MFVideoTransFunc_709, MFVideoTransferMatrix_BT709,
    eAVEncCommonRateControlMode_PeakConstrainedVBR, eAVEncCommonRateControlMode_Quality, eAVEncH264VProfile_High,
};
use windows::core::GUID;

pub const SOUND_PACE: u32 = 48_000;

const KEY_FRAME_SECONDS: u32 = 2;
const FALLBACK_BITS: u32 = 8_000_000;
const CAREFUL: u32 = 66;
const MOST_CAREFUL_PIXELS: u64 = 1920 * 1080 * 120;
const COMPARED_FRAMES: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub width: u32,
    pub height: u32,
    pub rate: u32,
}

pub fn pair(first: u32, second: u32) -> u64 {
    u64::from(first) << 32 | u64::from(second)
}

pub fn halves(value: u64) -> (u32, u32) {
    ((value >> 32) as u32, value as u32)
}

pub fn picture(kind: GUID, shape: Shape) -> Result<IMFMediaType> {
    unsafe {
        let media = MFCreateMediaType()?;
        media.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        media.SetGUID(&MF_MT_SUBTYPE, &kind)?;
        media.SetUINT64(&MF_MT_FRAME_SIZE, pair(shape.width, shape.height))?;
        media.SetUINT64(&MF_MT_FRAME_RATE, pair(shape.rate, 1))?;
        media.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pair(1, 1))?;
        media.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        media.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
        media.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32)?;
        media.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32)?;
        media.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)?;
        Ok(media)
    }
}

pub fn packed_picture(codec: Codec, shape: Shape, bits: Option<u32>) -> Result<IMFMediaType> {
    let media = picture(codec.subtype(), shape)?;
    unsafe {
        media.SetUINT32(&MF_MT_MAX_KEYFRAME_SPACING, shape.rate * KEY_FRAME_SECONDS)?;
        media.SetUINT32(&MF_MT_AVG_BITRATE, bits.unwrap_or(FALLBACK_BITS))?;
        if codec == Codec::H264 {
            media.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)?;
        }
    }
    Ok(media)
}

pub fn packing(
    codec: Codec,
    quality: Quality,
    bits: Option<u32>,
    rate: u32,
) -> Result<IMFAttributes> {
    let packing = attributes()?;
    let mode = match bits {
        Some(_) => eAVEncCommonRateControlMode_PeakConstrainedVBR,
        None => eAVEncCommonRateControlMode_Quality,
    };
    unsafe {
        packing.SetUINT32(&CODECAPI_AVEncCommonRateControlMode, mode.0 as u32)?;
        if let Some(bits) = bits {
            packing.SetUINT32(&CODECAPI_AVEncCommonMeanBitRate, bits)?;
            packing.SetUINT32(&CODECAPI_AVEncCommonMaxBitRate, bits / 2 * 3)?;
        } else {
            packing.SetUINT64(&CODECAPI_AVEncVideoEncodeQP, quality.coarseness(codec))?;
        }
        packing.SetUINT32(&CODECAPI_AVEncMPVGOPSize, rate * KEY_FRAME_SECONDS)?;
    }
    Ok(packing)
}

pub fn refine(packing: &IMFAttributes, codec: Codec, shape: Shape) -> Result<()> {
    unsafe { packing.SetUINT32(&CODECAPI_AVEncVideoMaxNumRefFrame, COMPARED_FRAMES)? };
    if is_careful(codec, shape) {
        unsafe { packing.SetUINT32(&CODECAPI_AVEncCommonQualityVsSpeed, CAREFUL)? };
    }
    Ok(())
}

fn is_careful(codec: Codec, shape: Shape) -> bool {
    let pixels = u64::from(shape.width) * u64::from(shape.height) * u64::from(shape.rate);
    codec == Codec::Av1 && pixels <= MOST_CAREFUL_PIXELS
}

pub fn sound() -> Result<IMFMediaType> {
    let media = sound_like(MFAudioFormat_PCM, SOUND_PACE * 4)?;
    unsafe { media.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 4) }?;
    Ok(media)
}

pub fn packed_sound(quality: Quality) -> Result<IMFMediaType> {
    let media = sound_like(MFAudioFormat_AAC, quality.sound_bytes())?;
    unsafe { media.SetUINT32(&MF_MT_AAC_PAYLOAD_TYPE, 0) }?;
    Ok(media)
}

fn sound_like(kind: GUID, bytes: u32) -> Result<IMFMediaType> {
    unsafe {
        let media = MFCreateMediaType()?;
        media.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        media.SetGUID(&MF_MT_SUBTYPE, &kind)?;
        media.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, SOUND_PACE)?;
        media.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 2)?;
        media.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
        media.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, bytes)?;
        Ok(media)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_av1_that_leaves_time_is_packed_carefully() {
        let shape = |width, height, rate| Shape { width, height, rate };
        assert!(is_careful(Codec::Av1, shape(1920, 1080, 120)));
        assert!(is_careful(Codec::Av1, shape(2560, 1440, 60)));
        assert!(!is_careful(Codec::Av1, shape(2560, 1440, 120)));
        assert!(!is_careful(Codec::H264, shape(1920, 1080, 60)));
    }
}
