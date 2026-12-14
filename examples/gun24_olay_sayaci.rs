// Debug, OlayTipi değerlerini hata ayıklama amacıyla ekrana yazdırmamızı sağlar.
// PartialEq, İki OlayTipi değeri birbirine eşit mi diye (== veya !=) operatörleriyle karşılaştırabilmemizi sağlar.
// Eq, PartialEq ile birlikte çalışır ancak eşitlik karşılaştırmasının matematiksel olarak tam ve tutarlı (örneğin bir değerin her zaman kendisine eşit) olduğunu derleyiciye garanti eder. HashMap gibi yapılar bu garantiyi şart koşar.
// Hash, OlayTipi değerlerinden benzersiz bir özet (hash) kodu üretilmesini sağlar. Bu sayede OlayTipi'ni bir HashMap içinde anahtar (key) veya bir HashSet içinde eleman olarak kullanabiliriz.
// Farklı 2 değer aynı Hash'i üretebilir (çakışma, collision). HashMap bu yüzden
use std::collections::HashMap;
#[derive(Debug, PartialEq, Eq, Hash)]
enum OlayTipi {
    View,
    Cart,
    Purchase,
}

fn olay_oku(metin: &str) -> Result<OlayTipi, String> {
    match metin {
        "view" => Ok(OlayTipi::View),
        "cart" => Ok(OlayTipi::Cart),
        "purchase" => Ok(OlayTipi::Purchase),
        diger => Err(format!("Bilinmeyen olay: '{diger}'")), // "" de ekrana yazdırılabilmesi adına değişkeni tek tırnaklar arasına alıyoruz.
    }
}
fn main() {
    let mut sayac = HashMap::<OlayTipi, u32>::new();
    let olaylar = [
        "view", "cart", "view", "purchase", "view", "clik", "cart", "",
    ];
    for olay in &olaylar {
        match olay_oku(olay) {
            Ok(tip) => {
                *sayac.entry(tip).or_insert(0) += 1; // hashmap'e ekle sayacı artır.
            }
            Err(hata) => eprintln!("Hata: {hata}"),
        }
    }
    let sira = [OlayTipi::View, OlayTipi::Cart, OlayTipi::Purchase];
    for tip in &sira {
        let adet = sayac.get(tip).unwrap_or(&0);
        println!("{:?}: {}", tip, adet)
    }
    let purchase = *sayac.get(&OlayTipi::Purchase).unwrap_or(&0); // varsa değeri al yoksa değeri 0 yap.
    let view = *sayac.get(&OlayTipi::View).unwrap_or(&0);
    let sonuc = (purchase * 100).checked_div(view);
    match sonuc {
        Some(deger) => println!("Dönüşüm oranı: %{}", deger),
        None => println!("View eventi yok."),
    }
    // gerçekte oran %33.33 ancak tam sayı bölmesi küsüratı atıyor.
}
