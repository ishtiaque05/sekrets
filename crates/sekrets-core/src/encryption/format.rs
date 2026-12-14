use argon2::{Algorithm, Argon2, Params, Version};
use hkdf::Hkdf;
use sha2::Sha512;
use zeroize::Zeroizing;

use crate::types::FileError;

/// On-disk cryptographic container format of a `sekrets.enc` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultFormat {
    /// Legacy v1 format: `<22-char base64 salt>\n<AES-256-GCM ciphertext || 16B tag>`
    /// using Argon2id (19 MiB, t=2, p=1) and key prefix as nonce.
    V1LegacyAesGcm,
    /// Quantum-hardened v2 format: binary authenticated header + Argon2id (64 MiB, t=3, p=4)
    /// + 256-bit salt + HKDF-SHA-512 subkeys + cascaded AES-256-GCM & XChaCha20-Poly1305
    /// + 256-bit key-committing HMAC-SHA-512/256 tag.
    V2QuantumHardened,
}

impl VaultFormat {
    pub fn label(self) -> &'static str {
        match self {
            VaultFormat::V1LegacyAesGcm => "Legacy v1 (AES-256-GCM)",
            VaultFormat::V2QuantumHardened => "Quantum-Hardened v2",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            VaultFormat::V1LegacyAesGcm => "v1",
            VaultFormat::V2QuantumHardened => "v2",
        }
    }
}

pub const V2_MAGIC_PREFIX: [u8; 5] = *b"\x89SKR\x00";
pub const V2_MAGIC: [u8; 8] = *b"\x89SKR\x00\x02\x00\x00";
pub const V2_VERSION: u8 = 2;
pub const V2_CIPHER_SUITE_PQ_CASCADED: u8 = 1;
pub const V2_KDF_ARGON2ID: u8 = 1;
pub const V2_HEADER_LEN: usize = 94;
pub const V2_SALT_LEN: usize = 32;
pub const V2_AES_NONCE_LEN: usize = 12;
pub const V2_XCHACHA_NONCE_LEN: usize = 24;
pub const V2_AES_TAG_LEN: usize = 16;
pub const V2_XCHACHA_TAG_LEN: usize = 16;
pub const V2_MAC_LEN: usize = 32;

const MIN_M_COST: u32 = 64;
const MAX_M_COST: u32 = 1_048_576; // 1 GiB upper bound prevents memory-DoS via malformed header
const MIN_T_COST: u32 = 1;
const MAX_T_COST: u32 = 32;
const MIN_P_COST: u32 = 1;
const MAX_P_COST: u32 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdfParams {
    pub m_cost: u32,
    pub t_cost: u32,
    pub p_cost: u32,
}

impl KdfParams {
    /// Production parameters: Argon2id with 64 MiB memory, 3 iterations, 4 lanes.
    pub const PRODUCTION: Self = Self {
        m_cost: 65_536,
        t_cost: 3,
        p_cost: 4,
    };

    /// Fast parameters used only during automated tests so large suites stay responsive.
    #[cfg(any(test, feature = "test-utils"))]
    pub const TEST_FAST: Self = Self {
        m_cost: 1_024,
        t_cost: 1,
        p_cost: 1,
    };

    pub fn default_for_build() -> Self {
        #[cfg(any(test, feature = "test-utils"))]
        {
            Self::TEST_FAST
        }
        #[cfg(not(any(test, feature = "test-utils")))]
        {
            Self::PRODUCTION
        }
    }

    pub fn validate(self) -> Result<(), FileError> {
        if !(MIN_M_COST..=MAX_M_COST).contains(&self.m_cost)
            || !(MIN_T_COST..=MAX_T_COST).contains(&self.t_cost)
            || !(MIN_P_COST..=MAX_P_COST).contains(&self.p_cost)
            || self.m_cost < 8 * self.p_cost
        {
            return Err(FileError::CorruptFile(format!(
                "invalid Argon2id parameters in v2 header (m={}, t={}, p={})",
                self.m_cost, self.t_cost, self.p_cost
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct V2Header {
    pub kdf: KdfParams,
    pub ext_len: u16,
    pub salt: [u8; V2_SALT_LEN],
    pub aes_nonce: [u8; V2_AES_NONCE_LEN],
    pub xchacha_nonce: [u8; V2_XCHACHA_NONCE_LEN],
}

impl V2Header {
    pub fn total_len(&self) -> usize {
        V2_HEADER_LEN + usize::from(self.ext_len)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(V2_HEADER_LEN);
        out.extend_from_slice(&V2_MAGIC);
        out.push(V2_VERSION);
        out.push(V2_CIPHER_SUITE_PQ_CASCADED);
        out.push(V2_KDF_ARGON2ID);
        out.push(0); // flags
        out.extend_from_slice(&self.kdf.m_cost.to_le_bytes());
        out.extend_from_slice(&self.kdf.t_cost.to_le_bytes());
        out.extend_from_slice(&self.kdf.p_cost.to_le_bytes());
        out.extend_from_slice(&self.ext_len.to_le_bytes());
        out.extend_from_slice(&self.salt);
        out.extend_from_slice(&self.aes_nonce);
        out.extend_from_slice(&self.xchacha_nonce);
        out
    }

    pub fn parse(raw: &[u8]) -> Result<Self, FileError> {
        if !raw.starts_with(&V2_MAGIC_PREFIX) {
            return Err(FileError::CorruptFile(
                "not a sekrets v2 container".to_string(),
            ));
        }

        if raw.len() < V2_HEADER_LEN {
            return Err(FileError::CorruptFile(format!(
                "the sekrets v2 header is {} bytes, shorter than the required {} bytes",
                raw.len(),
                V2_HEADER_LEN
            )));
        }

        let marker_version = raw[5];
        let version = raw[8];
        if marker_version > V2_VERSION {
            return Err(FileError::UnsupportedFormatVersion(marker_version));
        }
        if version > V2_VERSION {
            return Err(FileError::UnsupportedFormatVersion(version));
        }
        if raw[..8] != V2_MAGIC || version != V2_VERSION {
            return Err(FileError::CorruptFile(
                "unrecognized sekrets v2 magic header".to_string(),
            ));
        }

        let cipher_suite = raw[9];
        let kdf_id = raw[10];
        let flags = raw[11];
        if cipher_suite != V2_CIPHER_SUITE_PQ_CASCADED {
            return Err(FileError::CorruptFile(format!(
                "unsupported cipher suite id {}",
                cipher_suite
            )));
        }
        if kdf_id != V2_KDF_ARGON2ID {
            return Err(FileError::CorruptFile(format!(
                "unsupported KDF id {}",
                kdf_id
            )));
        }
        if flags != 0 {
            return Err(FileError::CorruptFile(format!(
                "unsupported v2 header flags {:#x}",
                flags
            )));
        }

        let m_cost = u32::from_le_bytes([raw[12], raw[13], raw[14], raw[15]]);
        let t_cost = u32::from_le_bytes([raw[16], raw[17], raw[18], raw[19]]);
        let p_cost = u32::from_le_bytes([raw[20], raw[21], raw[22], raw[23]]);
        let kdf = KdfParams {
            m_cost,
            t_cost,
            p_cost,
        };
        kdf.validate()?;

        let ext_len = u16::from_le_bytes([raw[24], raw[25]]);
        let min_total =
            V2_HEADER_LEN + usize::from(ext_len) + V2_AES_TAG_LEN + V2_XCHACHA_TAG_LEN + V2_MAC_LEN;
        if raw.len() < min_total {
            return Err(FileError::CorruptFile(format!(
                "the encrypted v2 body is {} bytes, shorter than the minimum {} bytes",
                raw.len(),
                min_total
            )));
        }

        let mut salt = [0u8; V2_SALT_LEN];
        salt.copy_from_slice(&raw[26..58]);
        let mut aes_nonce = [0u8; V2_AES_NONCE_LEN];
        aes_nonce.copy_from_slice(&raw[58..70]);
        let mut xchacha_nonce = [0u8; V2_XCHACHA_NONCE_LEN];
        xchacha_nonce.copy_from_slice(&raw[70..94]);

        Ok(Self {
            kdf,
            ext_len,
            salt,
            aes_nonce,
            xchacha_nonce,
        })
    }
}

pub struct V2Subkeys {
    pub aes_key: Zeroizing<[u8; 32]>,
    pub xchacha_key: Zeroizing<[u8; 32]>,
    pub mac_key: Zeroizing<[u8; 32]>,
}

/// Derives the 512-bit Argon2id master key and expands three domain-separated
/// 256-bit subkeys (AES-256-GCM, XChaCha20-Poly1305, and key-committing HMAC-SHA-512).
pub fn derive_v2_subkeys(
    password: &str,
    salt: &[u8; V2_SALT_LEN],
    kdf: KdfParams,
) -> Result<V2Subkeys, FileError> {
    kdf.validate()?;
    let params = Params::new(kdf.m_cost, kdf.t_cost, kdf.p_cost, Some(64))
        .map_err(|err| FileError::HashingError(err.to_string()))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut master_key = Zeroizing::new([0u8; 64]);
    argon2
        .hash_password_into(password.as_bytes(), salt, &mut *master_key)
        .map_err(|err| FileError::HashingError(err.to_string()))?;

    let hk = Hkdf::<Sha512>::new(Some(salt), &*master_key);

    let mut aes_key = Zeroizing::new([0u8; 32]);
    let mut xchacha_key = Zeroizing::new([0u8; 32]);
    let mut mac_key = Zeroizing::new([0u8; 32]);

    hk.expand(b"sekrets-v2-aes256gcm-key", &mut *aes_key)
        .map_err(|err| FileError::KeyGenerationError(err.to_string()))?;
    hk.expand(b"sekrets-v2-xchacha20poly1305-key", &mut *xchacha_key)
        .map_err(|err| FileError::KeyGenerationError(err.to_string()))?;
    hk.expand(b"sekrets-v2-commit-mac-key", &mut *mac_key)
        .map_err(|err| FileError::KeyGenerationError(err.to_string()))?;

    Ok(V2Subkeys {
        aes_key,
        xchacha_key,
        mac_key,
    })
}

/// Inspects raw file bytes to determine whether the file is v2 or legacy v1.
pub fn detect_format_from_bytes(raw: &[u8]) -> Result<VaultFormat, FileError> {
    if raw.starts_with(&V2_MAGIC_PREFIX) {
        V2Header::parse(raw)?;
        Ok(VaultFormat::V2QuantumHardened)
    } else {
        Ok(VaultFormat::V1LegacyAesGcm)
    }
}
