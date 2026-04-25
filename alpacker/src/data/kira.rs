use crate::{Asset, AssetResult, Pack};
use kira::sound::{FromFileError, static_sound::StaticSoundData};
use std::{io::Cursor, path::Path};

impl Asset for StaticSoundData {
    type Error = FromFileError;

    fn load(pack: &mut impl Pack, path: impl AsRef<Path>) -> AssetResult<Self> {
        let vec = pack.get::<Vec<u8>>(path)?;
        let cursor = Cursor::new(vec);
        let sound = StaticSoundData::from_cursor(cursor)?;

        Ok(sound)
    }
}
