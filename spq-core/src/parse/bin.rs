use anyhow::{bail, Result};
use spirv::{MAGIC_NUMBER, MAJOR_VERSION, MINOR_VERSION};
use std::{convert::TryInto, iter::FromIterator};

use super::Instrs;

const HEADER_LEN: usize = 5;

#[derive(Debug, Clone)]
pub struct SpirvHeader {
    pub magic: u32,
    pub version: u32,
    pub generator: u32,
    pub bound: u32,
    pub schema: u32,
}
impl Default for SpirvHeader {
    fn default() -> Self {
        SpirvHeader {
            magic: MAGIC_NUMBER,
            version: ((MAJOR_VERSION as u32) << 16) | ((MINOR_VERSION as u32) << 8),
            generator: 0,
            bound: 0,
            schema: 0,
        }
    }
}
impl SpirvHeader {
    pub fn new(version: u32, generator: u32) -> Self {
        SpirvHeader {
            version,
            generator,
            ..Default::default()
        }
    }
    pub fn words(&self) -> [u32; 5] {
        [
            self.magic,
            self.version,
            self.generator,
            self.bound,
            self.schema,
        ]
    }
}

/// SPIR-V program binary.
#[derive(Debug, Default, Clone)]
pub struct SpirvBinary(Vec<u32>);
impl From<Vec<u32>> for SpirvBinary {
    fn from(x: Vec<u32>) -> Self {
        SpirvBinary(x)
    }
}
impl From<&[u32]> for SpirvBinary {
    fn from(x: &[u32]) -> Self {
        SpirvBinary(x.to_owned())
    }
}
impl FromIterator<u32> for SpirvBinary {
    fn from_iter<I: IntoIterator<Item = u32>>(iter: I) -> Self {
        SpirvBinary(iter.into_iter().collect::<Vec<u32>>())
    }
}
impl From<&[u8]> for SpirvBinary {
    fn from(x: &[u8]) -> Self {
        if x.len() % 4 != 0 {
            return SpirvBinary::default();
        }
        x.chunks_exact(4)
            .map(|x| x.try_into().unwrap())
            .map(match x.get(..4) {
                Some(magic) if magic == MAGIC_NUMBER.to_le_bytes() => u32::from_le_bytes,
                Some(magic) if magic == MAGIC_NUMBER.to_be_bytes() => u32::from_be_bytes,
                _ => return SpirvBinary::default(),
            })
            .collect::<SpirvBinary>()
    }
}
impl From<Vec<u8>> for SpirvBinary {
    fn from(x: Vec<u8>) -> Self {
        SpirvBinary::from(x.as_ref() as &[u8])
    }
}

impl SpirvBinary {
    pub fn words(&self) -> &[u32] {
        &self.0
    }
    pub fn into_words(self) -> Vec<u32> {
        self.0
    }
    pub fn into_bytes(self) -> Vec<u8> {
        self.0
            .iter()
            .flat_map(|x| x.to_le_bytes().to_vec())
            .collect::<Vec<u8>>()
    }

    pub fn instrs(&self) -> Result<Instrs<'_>> {
        let words = self.words();
        if words.len() < HEADER_LEN {
            bail!("missing or incomplete SPIR-V header");
        }
        if words[0] != MAGIC_NUMBER {
            bail!("invalid SPIR-V magic number");
        }
        Instrs::new(&words[HEADER_LEN..])
    }

    pub fn header(&self) -> Option<SpirvHeader> {
        let header = self.words().get(..HEADER_LEN)?;
        Some(SpirvHeader {
            magic: header[0],
            version: header[1],
            generator: header[2],
            bound: header[3],
            schema: header[4],
        })
    }
}
