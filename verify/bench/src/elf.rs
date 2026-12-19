//! What an ELF's headers say about it: the size of its `.text` section and its sBPF version (the
//! System V ABI's "ELF Header" and "Sections", in their 64-bit little-endian form).

use std::fmt;

/// Why the headers could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElfError {
    /// The file does not start as a 64-bit little-endian ELF.
    NotElf64,
    /// A header or a name lies past the end of the file.
    Truncated,
    /// The section headers have no section named `.text`.
    NoText,
}

const MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];
const CLASS_64: u8 = 2;
const LITTLE_ENDIAN: u8 = 1;
const SECTION_HEADER_BYTES: u64 = 64;
/// Where the header keeps `e_flags`, in which an sBPF ELF states its version (`solana-sbpf` 0.23.0,
/// `elf.rs`, `get_sbpf_version`).
const E_FLAGS: u64 = 0x30;
/// The sBPF versions `solana-sbpf` 0.23.0 knows, numbered as `e_flags` numbers them.
const SBPF_VERSIONS: u32 = 5;

/// The sBPF version an ELF states in its `e_flags`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SbpfVersion(pub u32);

impl fmt::Display for SbpfVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 < SBPF_VERSIONS {
            write!(formatter, "v{}", self.0)
        } else {
            write!(formatter, "e_flags {}, no sBPF version", self.0)
        }
    }
}

/// The sBPF version `elf` states.
///
/// # Errors
/// [`ElfError`] for a file that is not a 64-bit little-endian ELF, or one cut short.
pub fn sbpf_version(elf: &[u8]) -> Result<SbpfVersion, ElfError> {
    check_header(elf)?;
    read_u32(elf, E_FLAGS).map(SbpfVersion)
}

fn check_header(elf: &[u8]) -> Result<(), ElfError> {
    if elf.get(0..4) != Some(&MAGIC[..])
        || elf.get(4) != Some(&CLASS_64)
        || elf.get(5) != Some(&LITTLE_ENDIAN)
    {
        return Err(ElfError::NotElf64);
    }
    Ok(())
}
const TEXT: &[u8] = b".text";

/// The bytes of the `.text` section of `elf`, as its section header gives them.
///
/// # Errors
/// [`ElfError`] for a file that is not a 64-bit little-endian ELF, one cut short, or one with no
/// `.text` section.
pub fn text_bytes(elf: &[u8]) -> Result<u64, ElfError> {
    check_header(elf)?;
    let table = read_u64(elf, 0x28)?;
    let entry_bytes = u64::from(read_u16(elf, 0x3a)?);
    let sections = u64::from(read_u16(elf, 0x3c)?);
    let names_index = u64::from(read_u16(elf, 0x3e)?);
    let table_end = sections
        .checked_mul(SECTION_HEADER_BYTES)
        .and_then(|bytes| bytes.checked_add(table));
    let fits = table_end.is_some_and(|end| end <= elf.len() as u64);
    if entry_bytes != SECTION_HEADER_BYTES || names_index >= sections || !fits {
        return Err(ElfError::Truncated);
    }
    let header = |index: u64| {
        index
            .checked_mul(SECTION_HEADER_BYTES)
            .and_then(|at| at.checked_add(table))
    };
    let names = header(names_index).ok_or(ElfError::Truncated)?;
    let string_table = read_u64(elf, names.checked_add(24).ok_or(ElfError::Truncated)?)?;
    for index in 0..sections {
        let at = header(index).ok_or(ElfError::Truncated)?;
        let name_offset = string_table
            .checked_add(u64::from(read_u32(elf, at)?))
            .ok_or(ElfError::Truncated)?;
        if name_is(elf, name_offset, TEXT)? {
            return read_u64(elf, at.checked_add(32).ok_or(ElfError::Truncated)?);
        }
    }
    Err(ElfError::NoText)
}

fn name_is(elf: &[u8], at: u64, name: &[u8]) -> Result<bool, ElfError> {
    let start = usize::try_from(at).map_err(|_| ElfError::Truncated)?;
    let rest = elf.get(start..).ok_or(ElfError::Truncated)?;
    let end = rest
        .iter()
        .position(|byte| *byte == 0)
        .ok_or(ElfError::Truncated)?;
    Ok(&rest[..end] == name)
}

fn read_bytes<const N: usize>(elf: &[u8], at: u64) -> Result<[u8; N], ElfError> {
    let start = usize::try_from(at).map_err(|_| ElfError::Truncated)?;
    let end = start.checked_add(N).ok_or(ElfError::Truncated)?;
    elf.get(start..end)
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or(ElfError::Truncated)
}

fn read_u16(elf: &[u8], at: u64) -> Result<u16, ElfError> {
    read_bytes(elf, at).map(u16::from_le_bytes)
}

fn read_u32(elf: &[u8], at: u64) -> Result<u32, ElfError> {
    read_bytes(elf, at).map(u32::from_le_bytes)
}

fn read_u64(elf: &[u8], at: u64) -> Result<u64, ElfError> {
    read_bytes(elf, at).map(u64::from_le_bytes)
}

impl fmt::Display for ElfError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotElf64 => "not a 64-bit little-endian ELF",
            Self::Truncated => "a section header or name lies past the end of the ELF",
            Self::NoText => "the ELF has no section named .text",
        })
    }
}

impl std::error::Error for ElfError {}

#[cfg(test)]
mod tests {
    use super::*;

    /// An ELF of our own: a header, then the names `.shstrtab` and `.text`, then three section
    /// headers (the empty one, the names, and `.text` of 24 bytes).
    fn elf(text_name: &[u8]) -> Vec<u8> {
        let mut file = vec![0u8; 64];
        file[..4].copy_from_slice(&MAGIC);
        file[4] = CLASS_64;
        file[5] = LITTLE_ENDIAN;
        let string_table = file.len() as u64;
        file.extend_from_slice(b"\0.shstrtab\0");
        let text_name_offset = file.len() as u64 - string_table;
        file.extend_from_slice(text_name);
        file.push(0);
        let table = file.len() as u64;
        file[0x28..0x30].copy_from_slice(&table.to_le_bytes());
        file[0x3a..0x3c].copy_from_slice(&64u16.to_le_bytes());
        file[0x3c..0x3e].copy_from_slice(&3u16.to_le_bytes());
        file[0x3e..0x40].copy_from_slice(&1u16.to_le_bytes());
        let text_name_offset = u32::try_from(text_name_offset).unwrap();
        for (name, offset, size) in [
            (0u32, 0u64, 0u64),
            (1, string_table, 11),
            (text_name_offset, 0, 24),
        ] {
            let mut header = vec![0u8; 64];
            header[..4].copy_from_slice(&name.to_le_bytes());
            header[24..32].copy_from_slice(&offset.to_le_bytes());
            header[32..40].copy_from_slice(&size.to_le_bytes());
            file.extend_from_slice(&header);
        }
        file
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn reads_the_size_of_the_text_section() {
        assert_eq!(text_bytes(&elf(b".text")), Ok(24));
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn refuses_an_elf_with_no_text_section() {
        assert_eq!(text_bytes(&elf(b".texts")), Err(ElfError::NoText));
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn refuses_a_file_that_is_not_a_64_bit_little_endian_elf() {
        assert_eq!(text_bytes(b"not an elf"), Err(ElfError::NotElf64));
        let mut big_endian = elf(b".text");
        big_endian[5] = 2;
        assert_eq!(text_bytes(&big_endian), Err(ElfError::NotElf64));
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn reads_the_sbpf_version_from_e_flags() {
        let mut file = elf(b".text");
        assert_eq!(
            sbpf_version(&file).map(|v| v.to_string()),
            Ok("v0".to_owned())
        );
        file[0x30] = 3;
        assert_eq!(sbpf_version(&file), Ok(SbpfVersion(3)));
        assert_eq!(SbpfVersion(3).to_string(), "v3");
        file[0x30] = 0x20;
        assert_eq!(
            sbpf_version(&file).map(|v| v.to_string()),
            Ok("e_flags 32, no sBPF version".to_owned())
        );
        assert_eq!(sbpf_version(&file[..0x32]), Err(ElfError::Truncated));
        assert_eq!(sbpf_version(b"not an elf"), Err(ElfError::NotElf64));
    }

    /// Verifies RQ-VER-071.
    #[test]
    fn refuses_an_elf_cut_short_at_any_byte() {
        let whole = elf(b".text");
        for length in 6..whole.len() {
            assert_eq!(
                text_bytes(&whole[..length]),
                Err(ElfError::Truncated),
                "{length}"
            );
        }
    }
}
