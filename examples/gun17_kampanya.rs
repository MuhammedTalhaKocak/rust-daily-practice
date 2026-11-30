/*
Elektronik + üye + tutar ≥ 1000 → "%15 üye indirimi" (guard kullan: if)
Elektronik + tutar 500–999 → "%5 indirim" (range pattern: 500..=999)
Herhangi bir kategori + tutar ≥ 2000 → "Ücretsiz kargo (2500 TL)" gibi, tutarı metne kat (@ binding: tutar @ 2000..)
Herhangi bir kategori + üye → "kitap kategorisinde üye puanı" gibi, kategoriyi metne kat
Diğer her şey → "Kampanya yok"
*/
struct Urun {
    kategori: String,
    tutar: u32,
    uye_mi: bool,
}
fn kampanya(urun: &Urun) -> String {
    match urun {
        Urun {
            kategori,
            uye_mi: true,
            tutar,
        } if kategori == "elektronik" && *tutar >= 1000 => "%15 üye indirimi".to_string(),
        Urun {
            kategori,
            tutar: 500..=999,
            ..
        } if kategori == "elektronik" => "%5 indirim".to_string(),
        Urun {
            tutar: tutar @ 2000..,
            ..
        } => {
            format!("Ücretsiz Kargo ({} TL)", tutar)
        }
        Urun {
            kategori,
            uye_mi: true,
            ..
        } => {
            format!("{kategori} kategorisinde üye puanı")
        }
        _ => "Kampanya yok".to_string(),
    }
}
fn main() {
    let sepet = [
        Urun {
            kategori: "elektronik".to_string(),
            tutar: 1500,
            uye_mi: true,
        },
        Urun {
            kategori: "elektronik".to_string(),
            tutar: 700,
            uye_mi: false,
        },
        Urun {
            kategori: "giyim".to_string(),
            tutar: 2500,
            uye_mi: false,
        },
        Urun {
            kategori: "kitap".to_string(),
            tutar: 300,
            uye_mi: true,
        },
        Urun {
            kategori: "kitap".to_string(),
            tutar: 300,
            uye_mi: false,
        },
    ];
    for urun in &sepet {
        println!("{}", kampanya(urun));
    }
}

// 3. koşul 1. koşulun üstüne çıkınca, sepet'in ilk ürünü %15 indirim alması gerekirken ücretsiz kargo indirimi aldı. Genel kuralın aşağıdaki özel kuralları yakalaması çok kolay olduğundan kurallar özelden genele doğru yazılmalıdır.
