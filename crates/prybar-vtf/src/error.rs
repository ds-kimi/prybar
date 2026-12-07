use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum Error {
    #[error("not a VTF file")]
    BadMagic,
    #[error("unsupported VTF version 7.{0}")]
    BadVersion(u32),
    #[error("VTF file is truncated")]
    Truncated,
    #[error("unsupported VTF image format {0}")]
    Format(i32),
    #[error("VTF size {0}x{1} is out of range")]
    Size(u32, u32),
    #[error("mip level {0} does not exist")]
    Mip(u8),
    #[error("texture size {width}x{height} is not a power of two (nearest: {}x{} or {}x{})", lower.0, lower.1, upper.0, upper.1)]
    NotPowerOfTwo {
        width: u32,
        height: u32,
        lower: (u32, u32),
        upper: (u32, u32),
    },
    #[error("pixel buffer holds {0} bytes, expected {1}")]
    Pixels(usize, usize),
    #[error("{0} VTF files cannot be re-encoded, only re-saved with changed flags")]
    NotReencodable(&'static str),
    #[error("the envmap flag sets the file layout and cannot be changed")]
    EnvmapFlag,
}

pub type Result<T> = std::result::Result<T, Error>;
