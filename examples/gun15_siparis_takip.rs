use std::fmt;
enum SiparisDurumu {
    Hazirlaniyor,
    Kargoda(String),
    TeslimEdildi,
    Iptal { sebep: String },
}
impl fmt::Display for SiparisDurumu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SiparisDurumu::Hazirlaniyor => write!(f, "Hazırlanıyor"),
            SiparisDurumu::Kargoda(kargo_firmasi) => write!(f, "Kargoda ({})", kargo_firmasi),
            SiparisDurumu::TeslimEdildi => write!(f, "Teslim edildi"),
            SiparisDurumu::Iptal { sebep } => write!(f, "İptal edildi ({})", sebep),
        }
    }
}
struct Siparis {
    id: u32,
    musteri: String,
    durum: SiparisDurumu,
}
impl Siparis {
    fn yazdir(&self) {
        println!("#{} {}: {}", self.id, self.musteri, self.durum);
    }
}
struct SiparisDefteri {
    siparisler: Vec<Siparis>,
}
impl SiparisDefteri {
    // Boş bir sipariş defteri oluştur ve döndür.
    // SiparisDefteri::new()
    fn new() -> Self {
        SiparisDefteri {
            siparisler: Vec::new(),
        }
    }
    // Var olan bir sipariş defterini ÖDÜNÇ ve üzerinde değişiklik yapılabilir şekilde ödünç al.
    // main'de tanımlanırken bu sipariş defteri mut şeklinde tanımlanmalıdır.
    // Buna bir Siparis türünde sipariş ekle, sahibi olmadığın nesneyi sahiplenemezsin. siparis'i sahip olarak al.
    // Sipariş defterini oluşturan siparisler field'ına bu siparis'i pushla.
    fn ekle(&mut self, siparis: Siparis) {
        self.siparisler.push(siparis)
    }
    // Ödünç bir sipariş defteri al, her bir siparişi güzel bir format'ta yazdır.

    fn listele(&self) {
        for siparis in &self.siparisler {
            siparis.yazdir();
        }
    }
    // Defter üzerinde sırayla siparişleri gez.
    fn bul(&self, id: u32) -> Option<&Siparis> {
        for siparis in &self.siparisler {
            // Her bir siparişi kontrol et. kullanıcının girdiği id'ye ait sipariş varsa bu siparişi döndür ve döngüden çık.
            // Fonksiyon sonunda olmadığımız için döndürme kısmında return kullanacağız.
            if siparis.id == id {
                return Some(siparis);
            }
        }
        None
    }
    // Sipariş bulunur ve durumu Hazirlaniyor ise durumunu Kargoda(firma) yapsın ve true döndürsün.
    // Diğer her durumda false döndürsün.
    fn kargola(&mut self, id: u32, firma: String) -> bool {
        for siparis in &mut self.siparisler {
            if siparis.id == id {
                return match siparis.durum {
                    SiparisDurumu::Hazirlaniyor => {
                        siparis.durum = SiparisDurumu::Kargoda(firma);
                        true
                    }
                    _ => false,
                };
            }
        }
        false
    }
}
fn main() {
    let mut benim_siparis_defterim = SiparisDefteri::new();
    benim_siparis_defterim.ekle(Siparis {
        id: 1,
        musteri: "Ali".to_string(),
        durum: SiparisDurumu::Hazirlaniyor,
    });
    benim_siparis_defterim.ekle(Siparis {
        id: 2,
        musteri: String::from("Ayşe"),
        durum: SiparisDurumu::Hazirlaniyor,
    });
    benim_siparis_defterim.ekle(Siparis {
        id: 3,
        musteri: String::from("Mehmet"),
        durum: SiparisDurumu::Iptal {
            sebep: "Stokta yok".to_string(),
        },
    });

    // Aramayı test et.
    let ilk_aranan = 2;
    match benim_siparis_defterim.bul(ilk_aranan) {
        Some(siparis) => siparis.yazdir(),
        None => println!("#{} bulunamadı", ilk_aranan),
    }
    let ikinci_aranan = 9;
    match benim_siparis_defterim.bul(ikinci_aranan) {
        Some(siparis) => siparis.yazdir(),
        None => println!("#{} bulunamadı", ikinci_aranan),
    }
    let kargoda_arananlar: [(u32, String); 3] = [
        (1, "Aras".to_string()),
        (3, "Yurtiçi".to_string()),
        (9, "MNG".to_string()),
    ];
    for (id, firma) in kargoda_arananlar {
        println!(
            "#{} kargolandı mı: {}",
            id,
            benim_siparis_defterim.kargola(id, firma)
        )
    }
    println!();
    benim_siparis_defterim.listele();
}
