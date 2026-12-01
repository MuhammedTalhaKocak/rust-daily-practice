fn main() {
    let girdiler = ["1250", "abc", "-50", "  300 ", "", "0"];
    for girdi in girdiler {
        match fiyat_oku(girdi) {
            Ok(fiyat) => println!("Başarılı '{girdi}' -> Fiyat: {fiyat}"), // fiyatı aldığımız yer aşağıdaki Ok(deger) kısmı.
            Err(hata) => eprintln!("Hata -> {hata}"),
        }
    }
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
            "'{girdi}' u32 tipine dönüştürülemedi. Hata açıklaması: {e}"
        )),
    }
}

// Result vs Option
// Result hata durumunu handle etmeyi ele alırken. Option ise, verinin var olup olmadığını handle etmeyi ele alır.
// Örneğin internetteki bir API'den veri çekerken, sunucu bize 404 gibi bir hata döndürürse bu durum RESULT ile ele alınır.
// Sunucu eğer başarılı bir şekilde veriyi bize verirse, veride bazı alanlar eksik olabilir. Bu durum ise OPTION ile ele alınır.
// Ayrıca Result'un Err kolu hatanın sebebini de taşır.
