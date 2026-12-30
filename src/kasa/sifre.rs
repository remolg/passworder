//! Şifreleme: scrypt ile anahtar, AES-256-GCM ile kasa. Dosya biçimi eski Passworder ile aynıdır.
use super::Sonuc;
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use serde_json::{Value, json};
use subtle::ConstantTimeEq as _;
use zeroize::Zeroizing;

pub type Anahtar = Zeroizing<[u8; 32]>;
const DOGRULAMA: &[u8] = b"passworder:master-key-check:v1";

pub fn rastgele<const N: usize>() -> [u8; N] {
    let mut b = [0; N];
    getrandom::fill(&mut b).expect("rastgele sayi uretilemedi");
    b
}

/// 0..n arasında yansız rastgele sayı.
pub fn rastgele_sayi(n: usize) -> usize {
    let (n, tavan) = (n as u32, u32::MAX - u32::MAX % n as u32);
    loop {
        let x = u32::from_le_bytes(rastgele::<4>());
        if x < tavan {
            return (x % n) as usize;
        }
    }
}

pub fn uuid() -> String {
    let mut b = rastgele::<16>();
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let s: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &s[..8], &s[8..12], &s[12..16], &s[16..20], &s[20..])
}

pub fn yeni_kdf() -> Value {
    json!({ "algorithm": "scrypt", "cost": 32768, "blockSize": 8, "parallelization": 1, "keyLength": 32,
            "saltB64": B64.encode(rastgele::<32>()) })
}

fn kdf_tuzu(k: &Value) -> Option<(u8, Vec<u8>)> {
    let tuz = B64.decode(k["saltB64"].as_str()?).ok()?;
    let us = match k["cost"].as_u64()? {
        16_384 => 14,
        32_768 => 15,
        65_536 => 16,
        _ => return None,
    };
    let tamam = k["algorithm"] == "scrypt"
        && k["blockSize"] == 8
        && k["parallelization"] == 1
        && k["keyLength"] == 32
        && (16..=64).contains(&tuz.len());
    tamam.then_some((us, tuz))
}
pub fn kdf_gecerli(k: &Value) -> bool {
    kdf_tuzu(k).is_some()
}

pub fn anahtar_uret(sifre: &str, kdf: &Value) -> Sonuc<Anahtar> {
    let (us, tuz) = kdf_tuzu(kdf).ok_or("errors.masterPasswordInvalid")?;
    let p = scrypt::Params::new(us, 8, 1).map_err(|_| "errors.unexpected")?;
    let mut k: Anahtar = Zeroizing::new([0; 32]);
    scrypt::scrypt(sifre.as_bytes(), &tuz, &p, &mut *k).map_err(|_| "errors.unexpected")?;
    Ok(k)
}

pub fn sifrele(k: &Anahtar, duz: &[u8]) -> Sonuc<Value> {
    let nonce = rastgele::<12>();
    let c = Aes256Gcm::new_from_slice(&k[..]).map_err(|_| "errors.unexpected")?;
    let tum = c.encrypt(&Nonce::from(nonce), duz).map_err(|_| "errors.unexpected")?;
    let (govde, etiket) = tum.split_at(tum.len() - 16);
    Ok(json!({ "nonceB64": B64.encode(nonce), "ciphertextB64": B64.encode(govde), "authTagB64": B64.encode(etiket) }))
}

pub fn coz(k: &Anahtar, b: &Value) -> Option<Zeroizing<Vec<u8>>> {
    let al = |ad: &str| B64.decode(b[ad].as_str()?).ok();
    let nonce: [u8; 12] = al("nonceB64")?.try_into().ok()?;
    let (mut govde, etiket) = (al("ciphertextB64")?, al("authTagB64")?);
    if etiket.len() != 16 {
        return None;
    }
    govde.extend(etiket);
    let c = Aes256Gcm::new_from_slice(&k[..]).ok()?;
    c.decrypt(&Nonce::from(nonce), govde.as_slice()).ok().map(Zeroizing::new)
}

pub fn json_sifrele(k: &Anahtar, v: &Value) -> Sonuc<Value> {
    let duz = Zeroizing::new(serde_json::to_vec(v).map_err(|_| "errors.unexpected")?);
    sifrele(k, &duz)
}
pub fn json_coz(k: &Anahtar, b: &Value) -> Option<Value> {
    serde_json::from_slice(&coz(k, b)?).ok()
}

pub fn dogrulama(k: &Anahtar) -> Sonuc<Value> {
    sifrele(k, DOGRULAMA)
}
pub fn dogru_mu(k: &Anahtar, b: &Value) -> bool {
    coz(k, b).is_some_and(|d| d.as_slice().ct_eq(DOGRULAMA).into())
}
