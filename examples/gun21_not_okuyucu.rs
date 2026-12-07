use std::{fmt::Display, num::ParseIntError};

// Ogrenci Struct'u ad -> String ve not -> u32 tutsun.
struct Ogrenci {
    ad: String,
    not: u32,
}

enum SatirHatasi {
    EksikAlan,
    BosAd,
    NotParse(ParseIntError),
    NotAraligi(u32),
}

impl From<ParseIntError> for SatirHatasi {
    fn from(value: ParseIntError) -> Self {
        SatirHatasi::NotParse(value)
    }
}

impl Display for SatirHatasi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SatirHatasi::EksikAlan => write!(f, "Satırda virgül yok"),
            SatirHatasi::BosAd => write!(f, "Ad boş olamaz"),
            SatirHatasi::NotParse(err) => write!(f, "Not sayıya çevrilemedi ({err})"),
            SatirHatasi::NotAraligi(not) => write!(f, "Not ({not}) 0-100 arasında olmalı"),
        }
    }
}
fn main() {
    let satirlar = [
        "Ali,85",
        "Ayşe,abc",
        "Mehmet",
        ",70",
        "Zeynep,105",
        "  Can , 92 ",
    ];
    let mut gecerli_ogrenciler: Vec<Ogrenci> = Vec::new();
    for (indeks, satir) in satirlar.iter().enumerate() {
        let sonuc = satir_oku(satir);
        match sonuc {
            Ok(ogrenci) => {
                gecerli_ogrenciler.push(ogrenci);
            }
            Err(hata) => {
                eprintln!("Satır {} atlandı: {}", indeks + 1, hata);
            }
        }
    }
    for ogrenci in &gecerli_ogrenciler {
        println!("{}: {}", ogrenci.ad, ogrenci.not);
    }
    println!(
        "{} öğrenci okundu, {} satır atlandı.",
        gecerli_ogrenciler.len(),
        (satirlar.len() - gecerli_ogrenciler.len())
    );
}

fn satir_oku(satir: &str) -> Result<Ogrenci, SatirHatasi> {
    let (ad, not_metni) = satir.split_once(",").ok_or(SatirHatasi::EksikAlan)?;
    let ad = ad.trim();
    let not_metni = not_metni.trim();
    if ad.is_empty() {
        return Err(SatirHatasi::BosAd);
    }
    let not = not_metni.parse::<u32>()?;
    if not > 100 {
        return Err(SatirHatasi::NotAraligi(not));
    }
    Ok(Ogrenci {
        ad: ad.to_string(),
        not,
    })
}
