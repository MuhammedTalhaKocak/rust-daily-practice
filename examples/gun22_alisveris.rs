// Eleman sayısı kesinlikle değişmeyecekse array kullanılır.
// Veri sayısı başlangıçta belli değilse veya sonradan ekleme/çıkarma yapılacaksa vec! makrosu kullanılır.
fn main() {
    let mut liste = vec!["süt", "ekmek", "yumurta", "süt", "peynir", "ekmek", "çay"];
    // 1. uzunluğu ve listede "çay" olup olmadığını bas.
    println!(
        "{} ürün, çay var mı: {}",
        liste.len(),
        liste.contains(&"çay")
    );
    // sort() çalıştır.
    // Rust'ta sort() metinleri (String veya &str) UTF-8 byte değerlerine göre sıralar.
    // Türkçe karakterler UTF-8'de 2 byte yer kaplar ve sayısal değerleri standart ingilizce harflerden (a-z) çok daha büyüktür.
    // Bu yüzden sort() bu harfleri alfabedeki yerlerine değil, listenin en sonuna atar:
    liste.sort();
    println!("{:?}", liste);
    liste.dedup();
    println!("{:?}", liste);
    liste.insert(0, "su");
    liste.push("zeytin");
    println!("{:?}", liste);
    let silinen_eleman = liste.remove(3);
    println!("Silinen: {silinen_eleman}");
    liste.retain(|u| *u != "ekmek"); // Koşul true ise tut, false ise sil.
    println!("{:?} -> {} ürün", liste, liste.len());
}

/*
sort olmadan dedup yapsaydık aynı elemanlar yan yana gelemeyeceği için dedup tekrarlı elemanları silemezdi.
Önce sıralayıp (sort) aynı elemanları yan yana getirip dedup yaptığımız için tekrarlı elemanlar silindi.
*/
