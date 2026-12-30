//! Şifre üretici, güç ölçüsü ve denetim.
use super::sifre::rastgele_sayi;
use super::veri::Kayit;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Secenek {
    pub uzunluk: usize,
    /// Büyük harf, küçük harf, rakam, simge.
    pub kume: [bool; 4],
}
impl Default for Secenek {
    fn default() -> Self {
        Secenek { uzunluk: 14, kume: [true; 4] }
    }
}
const KUMELER: [&str; 4] = ["ABCDEFGHJKLMNPQRSTUVWXYZ", "abcdefghijkmnopqrstuvwxyz", "23456789", "!@#$%^&*()-_=+[]{};:,.?"];

pub fn uret(s: Secenek) -> String {
    let secili: Vec<&[u8]> = (0..4).filter(|i| s.kume[*i]).map(|i| KUMELER[i].as_bytes()).collect();
    if secili.is_empty() {
        return String::new();
    }
    let hepsi: Vec<u8> = secili.concat();
    let al = |k: &[u8]| k[rastgele_sayi(k.len())];
    // Her gruptan en az bir karakter, gerisi hepsinden; sonra karıştırılır.
    let mut c: Vec<u8> = secili.iter().map(|k| al(k)).collect();
    while c.len() < s.uzunluk {
        c.push(al(&hepsi));
    }
    for i in (1..c.len()).rev() {
        c.swap(i, rastgele_sayi(i + 1));
    }
    c.iter().map(|b| *b as char).collect()
}

/// 0..4: çok zayıf, (1) çok zayıf, zayıf, orta, güçlü.
pub fn guc(s: &str) -> u8 {
    let n = s.encode_utf16().count();
    let var = |f: fn(char) -> bool| s.chars().any(f);
    (n >= 8) as u8
        + (n >= 14) as u8
        + (var(char::is_uppercase) && var(char::is_lowercase)) as u8
        + var(|c| !c.is_alphabetic()) as u8
}

/// Zayıf kayıtlar ve aynı şifreyi kullanan gruplar (kayıt sıra numaraları). Şifresiz notlara bakılmaz.
pub fn denetle(k: &[Kayit]) -> (Vec<usize>, Vec<Vec<usize>>) {
    let sifreli = || (0..k.len()).filter(|i| !k[*i].sifre.is_empty());
    let zayif = sifreli().filter(|i| guc(&k[*i].sifre) <= 2).collect();
    let mut gruplar: Vec<Vec<usize>> = Vec::new();
    for i in sifreli() {
        match gruplar.iter_mut().find(|g| k[g[0]].sifre == k[i].sifre) {
            Some(g) => g.push(i),
            None => gruplar.push(vec![i]),
        }
    }
    gruplar.retain(|g| g.len() > 1);
    (zayif, gruplar)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uretilen_her_gruptan_tasir() {
        for _ in 0..200 {
            let s = uret(Secenek { uzunluk: 8, ..Default::default() });
            assert_eq!(s.len(), 8);
            assert!(KUMELER.iter().all(|k| s.chars().any(|c| k.contains(c))), "{s}");
        }
        assert_eq!(uret(Secenek { uzunluk: 9, kume: [false; 4] }), "");
        assert_eq!((guc("abc"), guc("Abcdef12"), guc("Abcdefgh123456!")), (0, 3, 4));
        assert_eq!((guc("Çöğüşıkl"), guc("çöğüşıkl"), guc("şifre şifre")), (2, 1, 2));
    }
}
