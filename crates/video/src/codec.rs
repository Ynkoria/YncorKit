use crate::Result;
use crate::media::MediaSession;
use serde::{Deserialize, Serialize};
use windows::Win32::Media::MediaFoundation::{
    IMFActivate, MFMediaType_Video, MFT_CATEGORY_VIDEO_DECODER, MFT_CATEGORY_VIDEO_ENCODER,
    MFT_ENUM_FLAG, MFT_ENUM_FLAG_ASYNCMFT, MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SYNCMFT,
    MFT_REGISTER_TYPE_INFO, MFTEnumEx, MFVideoFormat_AV1, MFVideoFormat_H264, MFVideoFormat_HEVC,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::core::GUID;

const SOFTWARE: MFT_ENUM_FLAG = MFT_ENUM_FLAG(MFT_ENUM_FLAG_SYNCMFT.0 | MFT_ENUM_FLAG_ASYNCMFT.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Codec {
    Av1,
    Hevc,
    H264,
}

impl Codec {
    pub const ALL: [Self; 3] = [Self::Av1, Self::Hevc, Self::H264];

    pub fn name(self) -> &'static str {
        match self {
            Self::Av1 => "AV1",
            Self::Hevc => "H.265",
            Self::H264 => "H.264",
        }
    }

    pub fn survives_cuts(self) -> bool {
        self != Self::Hevc
    }

    pub(crate) fn subtype(self) -> GUID {
        match self {
            Self::Av1 => MFVideoFormat_AV1,
            Self::Hevc => MFVideoFormat_HEVC,
            Self::H264 => MFVideoFormat_H264,
        }
    }

    pub(crate) fn of(subtype: GUID) -> Option<Self> {
        Self::ALL.into_iter().find(|codec| codec.subtype() == subtype)
    }

    fn is_usable(self) -> bool {
        let has = |category, flags, is_encoder| exists(category, flags, self, is_encoder);
        let any = MFT_ENUM_FLAG(SOFTWARE.0 | MFT_ENUM_FLAG_HARDWARE.0);
        let encodes = match self {
            Self::H264 => true,
            _ => has(MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_HARDWARE, true),
        };
        encodes && has(MFT_CATEGORY_VIDEO_DECODER, any, false)
    }
}

pub fn available() -> Vec<Codec> {
    let Ok(_session) = MediaSession::open() else {
        return vec![Codec::H264];
    };
    Codec::ALL.into_iter().filter(|codec| codec.is_usable()).collect()
}

pub fn order_of_choice(wanted: Option<Codec>) -> Vec<Codec> {
    let mut codecs = available();
    if let Some(wanted) = wanted {
        codecs.sort_by_key(|codec| *codec != wanted);
    }
    codecs
}

fn exists(category: GUID, flags: MFT_ENUM_FLAG, codec: Codec, is_encoder: bool) -> bool {
    count(category, flags, codec, is_encoder).is_ok_and(|count| count > 0)
}

fn count(category: GUID, flags: MFT_ENUM_FLAG, codec: Codec, is_encoder: bool) -> Result<u32> {
    let kind = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: codec.subtype(),
    };
    let kind = Some(&raw const kind);
    let (input, output) = if is_encoder { (None, kind) } else { (kind, None) };
    let mut found: *mut Option<IMFActivate> = std::ptr::null_mut();
    let mut count = 0;
    unsafe {
        MFTEnumEx(category, flags, input, output, &mut found, &mut count)?;
        for index in 0..count as usize {
            drop((*found.add(index)).take());
        }
        CoTaskMemFree(Some(found.cast()));
    }
    Ok(count)
}
