use std::fmt::Display;
use std::num::ParseIntError;

enum SiparisHatasi {
    Parse(ParseIntError),
    SifirFiyat,
    AdetAraligi(u32),
}
// write makrosu metni alır, f (Formatter) tamponuna yazar. İşlemin başarılı olup olmadığını da Result adı verilen
// bir paketin (Ok(())) veya Err(...) içine koyup fmt fonksiyonunu çağıran yere teslim eder.
impl Display for SiparisHatasi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SiparisHatasi::Parse(err) => write!(f, "Girdi sayıya çevrilemedi ({err})"),
            SiparisHatasi::SifirFiyat => write!(f, "Fiyat sıfır olamaz"),
            SiparisHatasi::AdetAraligi(adet) => {
                write!(f, "Adet ({adet}) geçersiz, 1-10 arasında olmalı")
            }
        }
    }
}

impl From<ParseIntError> for SiparisHatasi {
    fn from(value: ParseIntError) -> Self {
        SiparisHatasi::Parse(value)
    }
}

fn fiyat_oku(girdi: &str) -> Result<u32, SiparisHatasi> {
    let fiyat = girdi.trim().parse::<u32>()?;
    if fiyat == 0 {
        return Err(SiparisHatasi::SifirFiyat);
    }
    Ok(fiyat)
}

fn adet_oku(girdi: &str) -> Result<u32, SiparisHatasi> {
    let adet = girdi.trim().parse::<u32>()?; // önce adet'i u32 tipine parse etmeyi dene.
    if (1..=10).contains(&adet) {
        Ok(adet)
    } else {
        Err(SiparisHatasi::AdetAraligi(adet))
    }
}
fn siparis_tutari(fiyat_girdi: &str, adet_girdi: &str) -> Result<u32, SiparisHatasi> {
    let fiyat = fiyat_oku(fiyat_girdi)?;
    let adet = adet_oku(adet_girdi)?;
    Ok(fiyat * adet)
}
fn main() {
    let girdiler = [("1250", "2"), ("abc", "2"), ("300", "15"), ("0", "1")];
    for (fiyat, adet) in girdiler {
        match siparis_tutari(fiyat, adet) {
            Ok(tutar) => println!("{fiyat} x {adet} = {tutar} TL"),
            Err(hata) => {
                // 1) Hata ne olursa olsun, Display ile mesajı bas
                eprintln!("Hata: {hata}");
                // 2) Sadece Parse ise ek ipucu ver; içteki hatayla işimiz yok, o yüzden _
                if let SiparisHatasi::Parse(_hata) = hata {
                    eprintln!("İpucu: sadece rakam girin");
                }
            }
        }
    }
}

// String hata vs enum hata:
// String hatada türü anlamak için metni okumak gerekir, metin değişince kod bozulur.
// Enum hatada tür, match / if let ile güvenle kontrol edilir; unutulan tür derleme hatası verir.
/*
Bu projede ne yaptık, önce girdi olarak aldığımız bir siparişte oluşabilecek hataları SiparisHatasi enumu altında topladık.
Buraya SifirFiyat ve AdetAraligi(u32) varyantlarını ekledik, girilen girdinin integer'a dönüştürülmemesi sonucunda elde edilen ParseIntError hatasını Parse'a wrap ederek Bu hatanın da SiparisHatasi olarak derleyici tarafından algılanmasını sağladık.
fiyat_oku fonksiyonunda girilen girdinin doğrudan u32 tipine parse edilmesini denedik eğer sonuç başarısız olursa "?" işareti from dönüşümünü uygulayarak ParseIntError'unu SiparisHatasi::Parse'a dönüştürdü.
Eğer fiyat 0 ise SifirFiyat hatasi ile fonksiyondan direk çıktık. Eğer hata yoksa fiyatı döndürerek, fonksiyonun dönüş tipine uymuş olduk. Ana fonksiyonda ise, 3 girdiye göre, fiyatın veya hatanın yazdırılmasını sağladık.
*/

// String esnek ama kırılgan, Enum ise katı ama güvenli.
