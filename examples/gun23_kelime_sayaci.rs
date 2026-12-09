use std::collections::HashMap;

fn ara(sayac: &HashMap<&str, u32>, kelime: &str) {}
fn main() {
    let cumle = "elma armut elma muz armut elma kiraz";
    let mut kelime_sayaci = HashMap::<&str, u32>::new();

    for kelime in cumle.split_whitespace() {
        let sayac = kelime_sayaci.entry(kelime).or_insert(0);
        *sayac += 1
    }
    let guncel_aranan = "elma";
    match kelime_sayaci.get(guncel_aranan) {
        Some(sayi) => println!("{guncel_aranan}: {sayi} kez"),
        None => println!("{guncel_aranan} bulunamadı"),
    }
    let ikinci_aranan = "çilek";
    match kelime_sayaci.get(ikinci_aranan) {
        Some(sayi) => println!("{ikinci_aranan}: {sayi} kez"),
        None => println!("{ikinci_aranan} bulunamadı"),
    }
    for (kelime, adet) in &kelime_sayaci {
        println!("{kelime}: {adet}");
    }
}
