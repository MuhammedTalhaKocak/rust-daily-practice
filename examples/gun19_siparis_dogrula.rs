fn main() -> Result<(), String> {
    let ciftler = [("1250", "2"), ("abc", "2"), ("300", "15"), ("0", "1")];
    for (fiyat, adet) in &ciftler {
        match siparis_tutari(fiyat, adet) {
            Ok(tutar) => println!("{fiyat} * {adet} -> {tutar} TL"),
            Err(hata) => eprintln!("Hata -> {hata}"),
        }
    }
    let toplam = siparis_tutari("100", "3");
    // let toplam = siparis_tutari("100","0"); // Bu kısım hata verir. Çünkü adet 0 olamaz.
    Ok(())
}

fn fiyat_oku(girdi: &str) -> Result<u32, String> {
    // turbofish operatörü derleyicinin dönüşüm yaparken tip çıkarımı yapamadığı durumlarda kullanılır.
    // turbofish alternatifi: let sonuc: Result<u32, _> = girdi.trim().parse();
    let sonuc = girdi.trim().parse::<u32>();
    // match'de en özelden genele gitmeye çalış.
    match sonuc {
        Ok(0) => Err("Fiyat sıfır olamaz".to_string()),
        Ok(deger) => Ok(deger),
        Err(e) => Err(format!(
            "'{girdi}' olarak girilen fiyat u32 tipine dönüştürülemedi. Hata açıklaması: {e}"
        )),
    }
}
fn adet_oku(girdi: &str) -> Result<u32, String> {
    match girdi.trim().parse::<u32>() {
        Ok(deger @ 1..=10) => Ok(deger),
        Ok(_) => Err("Adet 1-10 arasında olmalıdır.".to_string()),
        Err(e) => Err(format!(
            "'{girdi}' olarak girilen adet u32 tipine dönüştürülemedi. Hata açıklaması: {e}"
        )),
    }
}
fn siparis_tutari(fiyat_girdisi: &str, adet_girdisi: &str) -> Result<u32, String> {
    let fiyat = fiyat_oku(fiyat_girdisi)?;
    let adet = adet_oku(adet_girdisi)?;
    fiyat.checked_mul(adet).ok_or("Tutar çok büyük".to_string())
}
