use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Nonce,
};
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;
use std::io::{Read, Write};

pub const ENC_MAGIC: &[u8] = b"CLNCENC1";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const ITERATIONS: u32 = 100_000;

pub fn encrypt_bytes_clncenc1(plaintext: &[u8], password: &str) -> Result<Vec<u8>, String> {
    if password.trim().len() < 4 {
        return Err("Mật khẩu phải có ít nhất 4 ký tự".into());
    }

    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(plaintext).map_err(|e| e.to_string())?;
    let gz_data = encoder.finish().map_err(|e| e.to_string())?;

    let mut salt = [0u8; SALT_LEN];
    let mut nonce_bytes = [0u8; NONCE_LEN];
    getrandom::getrandom(&mut salt).map_err(|e| e.to_string())?;
    getrandom::getrandom(&mut nonce_bytes).map_err(|e| e.to_string())?;

    let mut key = [0u8; 32];
    pbkdf2_hmac::<Sha256>(password.as_bytes(), &salt, ITERATIONS, &mut key);

    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(
            nonce,
            Payload {
                msg: &gz_data,
                aad: ENC_MAGIC,
            },
        )
        .map_err(|_| "Lỗi mã hóa AES-256-GCM".to_string())?;

    let mut out = Vec::with_capacity(ENC_MAGIC.len() + SALT_LEN + NONCE_LEN + ciphertext.len());
    out.extend_from_slice(ENC_MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

pub fn decrypt_bytes_clncenc1(blob: &[u8], password: &str) -> Result<Vec<u8>, String> {
    let min_len = ENC_MAGIC.len() + SALT_LEN + NONCE_LEN + 16;
    if blob.len() < min_len {
        return Err("File mã hóa không hợp lệ hoặc bị hỏng".into());
    }
    if &blob[..ENC_MAGIC.len()] != ENC_MAGIC {
        return Err("Định dạng file mã hóa không đúng (không phải CLNCENC1)".into());
    }
    let mut off = ENC_MAGIC.len();
    let salt = &blob[off..off + SALT_LEN];
    off += SALT_LEN;
    let nonce_bytes = &blob[off..off + NONCE_LEN];
    off += NONCE_LEN;
    let ciphertext = &blob[off..];

    let mut key = [0u8; 32];
    pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, ITERATIONS, &mut key);

    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let nonce = Nonce::from_slice(nonce_bytes);
    let gz_data = cipher
        .decrypt(
            nonce,
            Payload {
                msg: ciphertext,
                aad: ENC_MAGIC,
            },
        )
        .map_err(|_| "Sai mật khẩu giải mã hoặc file bị hỏng".to_string())?;

    let mut decoder = GzDecoder::new(&gz_data[..]);
    let mut plain = Vec::new();
    decoder
        .read_to_end(&mut plain)
        .map_err(|e| format!("Lỗi giải nén dữ liệu: {}", e))?;

    if plain.len() < 16 || &plain[..16] != b"SQLite format 3\0" {
        return Err("Dữ liệu sau giải mã không phải SQLite hợp lệ".into());
    }
    Ok(plain)
}
