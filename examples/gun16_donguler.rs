fn main() {
    let mut stok = 20;
    let siparisler = [3, 5, 2, 8, 4, 6];
    let mut i = 0;
    while i < siparisler.len() && stok >= siparisler[i] {
        let siparis_adedi = siparisler[i];
        stok -= siparis_adedi;
        i += 1;
    }
    println!("{} sipariş karşılandı, kalan stok {}.", i, stok);

    let mut indeks = 0;

    let sonuc = loop {
        // Dizi boş mu?
        if indeks >= siparisler.len() {
            break None;
        }
        // Koşul sağlanırsa burası çalışacak.
        if siparisler[indeks] > 5 {
            break Some(indeks);
        }
        // Bu kısımda döngünün devamı için şart.
        indeks += 1;
    };

    match sonuc {
        Some(indeks) => println!("5'ten fazla siparişin olduğu ilk indeks: {}", indeks),
        None => println!("5'ten fazla siparişin olduğu bir gün bulunamadı."),
    }
    let depolar = [[3, 0, 7], [5, 0, 4]];
    'dis: for (kacinci_depo, kucuk_depo) in depolar.iter().enumerate() {
        for (indeks, deger) in kucuk_depo.iter().enumerate() {
            if *deger == 0 {
                println!("depo {}, raf {}", kacinci_depo, indeks);
                break 'dis;
            }
        }
    }
}

// İlk kontrol: stok adedi başlangıçta ve tükenirken siparişlerin adedinden fazla olmalı.
// İkinci kontrol: Stok adedinin bütün siparişlere yeteceği düşünülürse döngü diziler'in maksimum indeksinin dışına çıkabilir bu durumda indeks (i) en fazla dizinin uzunluğundan bir eksik olmalı ki `index out of bounds` hatası almayalım.
