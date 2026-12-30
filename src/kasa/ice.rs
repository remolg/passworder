//! Başka programlardan içe aktarma: Bitwarden JSON, Chrome CSV, KeePass CSV.
use super::Sonuc;
use super::veri::{Kayit, dolu};
use serde_json::Value;
use std::collections::HashMap;

pub const DOSYA_SINIRI: u64 = 10 * 1024 * 1024;
const KAYIT_SINIRI: usize = 10_000;
const GECERSIZ: &str = "errors.importFileInvalid";

/// Klasörler (dosyadaki kimlik, ad) ve kayıtlar; kaydın `klasor` alanı dosyadaki kimliktir.
pub type Gelen = (Vec<(String, String)>, Vec<Kayit>);

pub fn oku(icerik: &str, dosya_adi: &str) -> Sonuc<Gelen> {
    let icerik = icerik.strip_prefix('\u{feff}').unwrap_or(icerik);
    let t = icerik.trim();
    let (klasorler, kayitlar) = match t.chars().next() {
        None => return Err(GECERSIZ),
        Some('{' | '[') => bitwarden(t)?,
        _ => (Vec::new(), csv(icerik, dosya_adi)?),
    };
    if kayitlar.len() > KAYIT_SINIRI {
        return Err("errors.importTooLarge");
    }
    Ok((klasorler, kayitlar))
}

fn al(v: &Value) -> String {
    v.as_str().unwrap_or_default().trim().to_string()
}

fn bitwarden(t: &str) -> Sonuc<Gelen> {
    let v: Value = serde_json::from_str(t).map_err(|_| GECERSIZ)?;
    let ogeler = v["items"].as_array();
    let kayitlar: Vec<Kayit> = ogeler.into_iter().flatten().filter_map(bitwarden_ogesi).collect();
    if kayitlar.is_empty() && (v["encrypted"] == true || !v["salt"].is_null() && !v["kdfType"].is_null()) {
        return Err("errors.importFormatUnsupported");
    }
    if ogeler.is_none() {
        return Err(GECERSIZ);
    }
    let mut klasorler: Vec<(String, String)> = Vec::new();
    for f in v["folders"].as_array().into_iter().flatten() {
        let (id, ad) = (al(&f["id"]), al(&f["name"]));
        if !id.is_empty() && !ad.is_empty() && klasorler.iter().all(|k| k.0 != id) {
            klasorler.push((id, ad));
        }
    }
    Ok((klasorler, kayitlar))
}

fn bitwarden_ogesi(o: &Value) -> Option<Kayit> {
    let g = &o["login"];
    if o["type"] != 1 && g["username"].is_null() && g["password"].is_null() {
        return None;
    }
    let u = &g["uris"][0];
    Some(Kayit {
        servis: dolu(&al(&o["name"]))?,
        sifre: dolu(&al(&g["password"]))?,
        kullanici: al(&g["username"]),
        url: if u.is_string() { al(u) } else { al(&u["uri"]) },
        notlar: al(&o["notes"]),
        totp: al(&g["totp"]),
        klasor: dolu(&al(&o["folderId"])),
        ..Default::default()
    })
}

fn csv(icerik: &str, dosya_adi: &str) -> Sonuc<Vec<Kayit>> {
    let satirlar = csv_satirlari(icerik)?;
    let mut bas: HashMap<String, usize> = HashMap::new();
    for (i, h) in satirlar.first().ok_or(GECERSIZ)?.iter().enumerate() {
        if let Some(h) = dolu(h) {
            bas.entry(h.to_lowercase()).or_insert(i);
        }
    }
    let var = |a: &[&str]| a.iter().all(|x| bas.contains_key(*x));
    let chrome = var(&["name", "url", "username", "password"]);
    let keepass = var(&["title", "username", "password"]) || var(&["account", "login name", "password"]);
    let sutun = if chrome && !(keepass && dosya_adi.to_lowercase().contains("keepass")) {
        ["name", "username", "password", "url", if var(&["notes"]) { "notes" } else { "note" }]
    } else if !keepass {
        return Err(GECERSIZ);
    } else if var(&["account"]) {
        ["account", "login name", "password", "web site", "comments"]
    } else {
        ["title", "username", "password", "url", "notes"]
    };
    let kayit = |s: &Vec<String>| {
        let h = |i: usize| bas.get(sutun[i]).and_then(|n| s.get(*n)).map(|x| x.trim().to_string()).unwrap_or_default();
        Some(Kayit { servis: dolu(&h(0))?, kullanici: h(1), sifre: dolu(&h(2))?, url: h(3), notlar: h(4), ..Default::default() })
    };
    Ok(satirlar[1..].iter().filter_map(kayit).collect())
}

fn csv_satirlari(icerik: &str) -> Sonuc<Vec<Vec<String>>> {
    let (mut satirlar, mut satir, mut alan, mut tirnak) = (Vec::new(), Vec::new(), String::new(), false);
    let mut h = icerik.chars().peekable();
    while let Some(c) = h.next() {
        match c {
            '"' if tirnak && h.peek() == Some(&'"') => {
                h.next();
                alan.push('"');
            }
            '"' => tirnak = !tirnak,
            _ if tirnak => alan.push(c),
            ',' => satir.push(std::mem::take(&mut alan)),
            '\r' | '\n' => {
                if c == '\r' && h.peek() == Some(&'\n') {
                    h.next();
                }
                satir.push(std::mem::take(&mut alan));
                satirlar.push(std::mem::take(&mut satir));
            }
            _ => alan.push(c),
        }
    }
    if tirnak {
        return Err(GECERSIZ);
    }
    if !alan.is_empty() || !satir.is_empty() {
        satir.push(alan);
        satirlar.push(satir);
    }
    Ok(satirlar)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chrome_ve_keepass() {
        let (_, k) = oku("\u{feff}name,url,username,password,note\r\nA,https://a.x,ali,\"p,\"\"1\",n\r\n,,,,\nB,,b,,\n", "x.csv").unwrap();
        assert_eq!((k.len(), k[0].sifre.as_str(), k[0].notlar.as_str()), (1, "p,\"1", "n"));
        let (_, k) = oku("Account,Login Name,Password,Web Site,Comments\nX,u,p,w,c", "k.csv").unwrap();
        assert_eq!((k[0].servis.as_str(), k[0].url.as_str(), k[0].notlar.as_str()), ("X", "w", "c"));
        assert_eq!(oku("a,b\n1,2", "").unwrap_err(), GECERSIZ);
        assert_eq!(oku("name,url,username,password\n\"a", "").unwrap_err(), GECERSIZ);
    }
    #[test]
    fn bitwarden_dosyasi() {
        let j = r#"{"folders":[{"id":"f","name":"İş"}],"items":[{"type":1,"name":"G","folderId":"f","login":{"username":"u","password":"p","totp":"JBSW","uris":[{"uri":"https://g"}]}},{"type":2,"name":"not"}]}"#;
        let (f, k) = oku(j, "").unwrap();
        assert_eq!((f.len(), k.len(), k[0].klasor.as_deref(), k[0].url.as_str()), (1, 1, Some("f"), "https://g"));
        assert_eq!(oku(r#"{"encrypted":true,"items":[]}"#, "").unwrap_err(), "errors.importFormatUnsupported");
    }
}
