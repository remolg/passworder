//! Doğrulayıcı kodları (TOTP: SHA-1, 6 hane, 30 saniye).
use super::Sonuc;
use hmac::{Hmac, KeyInit as _, Mac as _};

const GECERSIZ: &str = "errors.totpSecretInvalid";

fn sadelestir(s: &str) -> Sonuc<String> {
    let t: String = s.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_uppercase();
    if t.is_empty() && s.trim().is_empty() {
        return Ok(String::new());
    }
    let govde = t.trim_end_matches('=');
    if govde.is_empty() || !govde.bytes().all(|b| matches!(b, b'A'..=b'Z' | b'2'..=b'7')) {
        return Err(GECERSIZ);
    }
    Ok(t)
}

fn yuzde_coz(s: &str) -> String {
    let b = s.as_bytes();
    let (mut c, mut i) = (Vec::new(), 0);
    while i < b.len() {
        let onalti = || u8::from_str_radix(s.get(i + 1..i + 3)?, 16).ok();
        match b[i] {
            b'%' if onalti().is_some() => {
                c.extend(onalti());
                i += 2;
            }
            b'+' => c.push(b' '),
            x => c.push(x),
        }
        i += 1;
    }
    String::from_utf8_lossy(&c).into_owned()
}

/// Elle yazılan anahtarı ya da `otpauth://totp/...` adresini anahtara çevirir.
pub fn anahtar(giris: &str) -> Sonuc<String> {
    let t = giris.trim();
    let kucuk = t.to_lowercase();
    if kucuk.starts_with("otpauth-migration:") {
        return Err("errors.totpQrUnsupported");
    }
    if !kucuk.starts_with("otpauth://") {
        return sadelestir(t);
    }
    let govde = &t["otpauth://".len()..];
    let (yol, sorgu) = govde.split_once('?').unwrap_or((govde, ""));
    if !yol.split('/').next().unwrap_or("").eq_ignore_ascii_case("totp") {
        return Err(GECERSIZ);
    }
    let gizli = sorgu.split('&').find_map(|p| p.strip_prefix("secret=")).map(yuzde_coz).unwrap_or_default();
    match sadelestir(&gizli)? {
        s if s.is_empty() => Err(GECERSIZ),
        s => Ok(s),
    }
}

/// Verilen andaki kod ve kalan saniye.
pub fn kod(gizli: &str, ms: i64) -> Option<(String, u32)> {
    let s = sadelestir(gizli).ok().filter(|s| !s.is_empty())?;
    let (mut anahtar, mut tampon, mut bit) = (Vec::new(), 0u32, 0);
    for b in s.trim_end_matches('=').bytes() {
        let d = if b >= b'A' { b - b'A' } else { b - b'2' + 26 };
        tampon = tampon << 5 | d as u32;
        bit += 5;
        if bit >= 8 {
            bit -= 8;
            anahtar.push((tampon >> bit) as u8);
        }
    }
    let sn = ms / 1000;
    let mut h = Hmac::<sha1::Sha1>::new_from_slice(&anahtar).ok()?;
    h.update(&((sn / 30) as u64).to_be_bytes());
    let o = h.finalize().into_bytes();
    let y = (o[19] & 15) as usize;
    let n = u32::from_be_bytes([o[y] & 0x7f, o[y + 1], o[y + 2], o[y + 3]]);
    Some((format!("{:06}", n % 1_000_000), 30 - (sn % 30) as u32))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rfc6238_ornekleri() {
        let g = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        for (sn, k) in [(59, "287082"), (1111111109, "081804"), (1234567890, "005924"), (2000000000, "279037")] {
            assert_eq!(kod(g, sn * 1000).unwrap().0, k);
        }
        assert_eq!(kod(g, 59_000).unwrap().1, 1);
        assert_eq!(kod(g, 60_000).unwrap().1, 30);
    }
    #[test]
    fn girisler() {
        assert_eq!(anahtar(" jbsw y3dp-ehpk 3pxp ").unwrap(), "JBSWY3DPEHPK3PXP");
        assert_eq!(anahtar("otpauth://totp/A:b?issuer=A&secret=jbswy3dpehpk3pxp").unwrap(), "JBSWY3DPEHPK3PXP");
        assert_eq!(anahtar(""), Ok(String::new()));
        assert!(anahtar("otpauth://hotp/A?secret=JBSW").is_err() && anahtar("abc1").is_err());
        assert_eq!(anahtar("otpauth-migration://x"), Err("errors.totpQrUnsupported"));
    }
}
