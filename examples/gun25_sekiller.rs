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
    let daire = Daire { yaricap: 2.0 };
    let dikdortgen = Dikdortgen { en: 3.0, boy: 4.0 };
    let kare = Kare { kenar: 3_f64 };

    println!("{}", daire.tanit());
    println!("{}", dikdortgen.tanit());
    println!("{}", kare.tanit());
}

/*
Not: impl Sekil for Kare yazarak Kare tipinin artık bir Sekil olduğunu Rust'a bildirdik. Ardından, Sekil trait'indeki hazır metotlar Kare için de aktif hale geldi.
*/
