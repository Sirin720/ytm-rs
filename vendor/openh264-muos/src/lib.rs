pub struct OpenH264API;
impl OpenH264API {
    pub fn from_source() -> Self { Self }
}

pub fn nal_units(data: &[u8]) -> impl Iterator<Item = &[u8]> {
    std::iter::once(data).filter(|_| false)
}

pub mod formats {
    pub trait YUVSource {
        fn dimensions(&self) -> (usize, usize) { (0, 0) }
        fn strides(&self) -> (usize, usize, usize) { (0, 0, 0) }
        fn y(&self) -> &[u8] { &[] }
        fn u(&self) -> &[u8] { &[] }
        fn v(&self) -> &[u8] { &[] }
        fn write_rgb8(&self, _: &mut [u8]) {}
        fn write_rgba8(&self, _: &mut [u8]) {}
    }
}

pub mod decoder {
    use super::*;
    #[derive(Clone, Copy, Debug)]
    pub enum Flush { NoFlush, Flush }
    #[derive(Default)]
    pub struct DecoderConfig;
    impl DecoderConfig {
        pub fn new() -> Self { Self }
        pub fn flush_after_decode(self, _: Flush) -> Self { self }
    }
    pub struct DecodedYUV;
    impl formats::YUVSource for DecodedYUV {}
    #[derive(Debug)]
    pub struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "video disabled") }
    }
    impl std::error::Error for Error {}
    pub struct Decoder;
    impl Decoder {
        pub fn with_api_config(_: OpenH264API, _: DecoderConfig) -> Result<Self, Error> { Err(Error) }
        pub fn decode(&mut self, _: &[u8]) -> Result<Option<DecodedYUV>, Error> { Ok(None) }
        pub fn flush_remaining(&mut self) -> Result<Vec<DecodedYUV>, Error> { Ok(Vec::new()) }
    }
}
