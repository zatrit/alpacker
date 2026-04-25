macro_rules! pack_type {
    ($ft: literal, $mod: ident::$use:ident) => {
        #[cfg(feature = $ft)]
        pub mod $mod;
        #[cfg(feature = $ft)]
        pub use ::alpacker::pack::$use;
    };
}

pack_type!("tar", tar::TarPack);
pack_type!("zstd", zstd::Zstd);
pack_type!("bzip2", bzip2::Bzip2);
pack_type!("lz4", lz4::Lz4);

pub mod codec;
