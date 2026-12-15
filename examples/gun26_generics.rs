use std::f64::consts::PI;

trait Sekil {
    fn ad(&self) -> String;
    fn alan(&self) -> f64;
    fn tanit(&self) -> String {
        format!("{} - alan: {:.2}", self.ad(), self.alan())
    }
}

struct Daire {
    yaricap: f64,
}

// Bir struct'a bir Trait'in yeteneklerini kazandırmak için dış kapsamda impl TraitAdi for StructAdi kalıbını kullanıp süslü parantez açarız.

impl Sekil for Daire {
    fn ad(&self) -> String {
        String::from("Daire")
    }
    fn alan(&self) -> f64 {
        self.yaricap.powi(2) * PI
    }
}

struct Dikdortgen {
    en: f64,
    boy: f64,
}

impl Sekil for Dikdortgen {
    fn ad(&self) -> String {
        String::from("Dikdörtgen")
    }
    fn alan(&self) -> f64 {
        self.en * self.boy
    }
}

struct Kare {
    kenar: f64,
}

impl Sekil for Kare {
    fn ad(&self) -> String {
        String::from("Kare")
    }
    fn alan(&self) -> f64 {
        self.kenar.powi(2)
    }
    fn tanit(&self) -> String {
        format!("Kare (kenar {}): alan {:.2}", self.kenar, self.alan())
    }
}

fn main() {
    let notlar = [72, 95, 88];
    let sicakliklar = [12.5, -3.0, 18.2];
    let harfler = ['k', 'z', 'a'];
    let bos: [i32; 0] = [];
    println!("En yüksek not: {:?}", en_buyuk(&notlar));
    println!("En yüksek sıcaklık: {:?}", en_buyuk(&sicakliklar));
    println!("En büyük harf: {:?}", en_buyuk(&harfler));
    println!("Boş liste: {:?}", en_buyuk(&bos));
    let daire = Daire { yaricap: 2.0 };
    let dikdortgen = Dikdortgen { en: 3.0, boy: 4.0 };
    let kare = Kare { kenar: 3_f64 };
    println!("Daire ile Kare: {} daha büyük", daha_buyuk(&daire, &kare));
    println!(
        "Kare ile Dikdörtgen: {} daha büyük",
        daha_buyuk(&kare, &dikdortgen)
    );
}

// Liste boş ise None, değilse en büyüğü Some ile döndür.
fn en_buyuk<T: PartialOrd + Copy>(liste: &[T]) -> Option<T> {
    match liste.first() {
        None => None,
        // her bir değeri gez, değer > max ise max = deger olsun.
        Some(&ilk_deger) => {
            let mut max = ilk_deger;
            // ilk elemanı zaten aldık. Karşılaştırmaya 2. elemandan itibaren başlıyoruz.
            for deger in liste.iter().skip(1) {
                if *deger > max {
                    max = *deger;
                }
            }
            Some(max)
        }
    }
}

// Alanı büyük olanın adını döndürsün. Daire ile Kare'yi, Kare ile Dikdörtgen'i karşılaştır.
fn daha_buyuk(a: &impl Sekil, b: &impl Sekil) -> String {
    if a.alan() >= b.alan() { a.ad() } else { b.ad() }
}

/*
Copy'i silince derleyicinin verdiği hata: cannot move out of a shared reference
Hatanın sebebi şu: fonksiyon listeyi ödünç alıyor &[T], yani sadece misafir. Bu durumda, ödünç aldığımız listeden
bir elemanı dışarıya taşımaya (move) çalışıyoruz. Misafir olduğumuz evden eşya götüremeyiz. Copy olunca eşyayı götürmüyoruz.
Kopyasını alıyoruz, orijinal veri yerinde duruyor.
*/
