use crate::blk::error::ParseError;

#[repr(u8)]
#[allow(non_camel_case_types)]
#[derive(Debug, Ord, PartialOrd, Eq, PartialEq, Hash, Copy, Clone, strum::Display)]
// BLK file type, always first byte of file
pub enum FileType {
	/// Unknown and unsupported
	BBF           = 0x00,
	/// BLK file with integrated name-map, no external map is required
	FAT           = 0x01,
	/// Same as FAT but with ZSTD compression
	FAT_ZSTD      = 0x02,
	/// Has name map externally stored
	SLIM          = 0x03,
	/// Same as SLIM but ZSTD compressed
	SLIM_ZSTD     = 0x04,
	/// Same as SLIM_ZSTD, but with a ZSTD dictionary
	SLIM_ZST_DICT = 0x05,
	/// Like FAT, but with each field always having a param_offset
	FAT_DEDUP = 0x06,
}

use FileType::*;
impl FileType {
	pub fn from_byte(input: u8) -> Result<Self, ParseError> {
		match input {
			0x00 => Ok(BBF),
			0x01 => Ok(FAT),
			0x02 => Ok(FAT_ZSTD),
			0x03 => Ok(SLIM),
			0x04 => Ok(SLIM_ZSTD),
			0x05 => Ok(SLIM_ZST_DICT),
			0x06 => Err(ParseError::Custom("BLK_DEDUP not implemented yet. Comment on https://github.com/Warthunder-Open-Source-Foundation/wt_blk/issues/32 if you encounter this".to_owned())),
			_ => Err(ParseError::UnrecognizedBlkHeader { header: input }),
		}
	}

	pub fn is_slim(&self) -> bool {
		match self {
			SLIM => true,
			SLIM_ZSTD => true,
			SLIM_ZST_DICT => true,
			FAT | FAT_ZSTD | FAT_DEDUP | BBF => false,
		}
	}

	pub fn is_zstd(&self) -> bool {
		match self {
			FAT_ZSTD => true,
			SLIM_ZSTD => true,
			SLIM_ZST_DICT => true,
			FAT | FAT_DEDUP | BBF | SLIM => false,
		}
	}

	pub fn needs_dict(&self) -> bool {
		*self == SLIM_ZST_DICT
	}
}
