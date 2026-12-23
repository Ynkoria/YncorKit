> [!CAUTION]
> ## ÖNEMLİ: YncorKit hâlâ geliştirme aşamasında
> **Bu uygulamaya asla %100 güvenmeyin.** Hatalı sonuç gösterebilir, bir sorunu gözden
> kaçırabilir veya bir onarım beklendiği gibi çalışmayabilir.
>
> - Kullanmadan önce önemli dosyalarınızı yedekleyin.
> - Onarım başlatmadan önce ne yapacağını okuyun, anlamadığınız bir işlemi onaylamayın.
> - İş yerinde veya kritik bir bilgisayarda kullanmayın.
>
> Yazılım, garanti verilmeden, olduğu gibi sunulur.

<p align="center"><img src="assets/icons/logo.svg" width="96" alt=""></p>
<h1 align="center">YncorKit</h1>
<p align="center">İmlecinizin yanında açılan araç çarkı ve Windows sorunlarını sade bir dille anlatan denetim, tek küçük uygulamada.</p>
<p align="center"><a href="https://www.rust-lang.org"><b>Rust</b></a> ile yazıldı, arayüzü <a href="https://www.gpui.rs"><b>GPUI</b></a> ile yapıldı</p>
<p align="center"><a href="README.md">English</a> · <b>Türkçe</b></p>

<p align="center"><img src="docs/wheel-open-tr.webp" width="440" alt="İmlecin çevresinde açılan araç çarkı"></p>

![Örnek verilerle YncorKit ana sayfası](docs/home-tr.png)

| Çark Düzenleyici | Tema & Görünüm |
| --- | --- |
| ![Çark düzenleyici](docs/wheel-tr.png) | ![Tema sayfası](docs/theme-tr.png) |

## İndirme

[Releases](../../releases) sayfasından zip dosyasını indirin, klasöre çıkarın ve
`YncorKit.exe` dosyasını açın. Kurulum gerekmez.

64 bit Windows 10 veya 11 gerekir. Dosya henüz kod imzası taşımadığı için Windows
SmartScreen uyarısı gösterebilir.

## Neden YncorKit?

Kız arkadaşımın bilgisayarına sürekli uzaktan bağlanıp sorunlarını çözüyordum. Ben bundan
keyif alıyordum ama o her seferinde biraz utanıyordu. Zamanında aynı şeyleri ben de
yaşadığım için onu iyi anlıyordum.

Kimse bilgisayarı bozulduğunda yardım istemekten çekinmesin istedim. Ben de bilgisayarı
hızlı kullanırken elimin altında duracak araçlar arıyordum. YncorKit böyle ortaya çıktı.

## Neler yapar?

### Araç çarkı

YncorKit saatin yanında bekler. **Alt + Mouse 5** veya **Alt + Shift + Space**, imlecin
çevresinde bir çark açar. Dilimlerini ve kısayollarını değiştirebilir, boyutunu %60 ile
%200 arasında ayarlayabilirsiniz.

- **Hızlı Not** yazdığınızı o günün altına kaydeder. Notlar sayfasında arayıp silebilirsiniz, uygulama kapanana kadar geri alınabilir.
- **Hesap Makinesi**: Shift + Enter ile ekranın sağında büyük bir panel olarak açılır; bilimsel işlemler, birimler ve döviz içerir. Ekrandaki bir işlemin üzerini sürükleyince hesaplar. Çok küçük veya alışılmadık yazıları okuyamayabilir.
- **Ekran Görüntüsü** seçtiğiniz alanı kaydeder ve kopyalar. Silinen görüntü Geri Dönüşüm Kutusu'na gider.
- **Renk Seçici** seçilen rengi sağ üstte ince bir şeritte tutar. Şeritten son renklere, tonlara, renk teorisine ve palet oluşturucuya ulaşılır.
- **Ekran Cetveli** piksel olarak ölçer.
- **Tema & Görünüm** bütün uygulamanın ve çarkın rengini, camını, köşelerini, parlamasını, yazı tipini ve animasyonunu değiştirir. Yazı tipi listesi bilgisayarda zaten kurulu olanları gösterir.
- **Ses Kontrol** Windows'un ve ses kullanan her programın sesini ayarlar.
- **Sistem Durumu** açık olduğu sürece işlemciyi, belleği, diski ve pili gösterir.
- Her aracın çark sayfasında kendi ayarları vardır.

Çark hiçbir onarımı kendiliğinden başlatmaz.

### Sorunları bulma

YncorKit, Windows'un Olay Görüntüleyicisi'nde tuttuğu kritik hata ve uyarıları okur,
önemli olanları ayırır ve sade bir dille açıklar.

- Son 7 günün, son 30 günün veya bütün sistem, program ve yazdırma kayıtlarını okur.
- İnternet bağlantısını, önemli servisleri, yazdırma kuyruğunu ve boş disk alanını denetler.
- Her sonucu etiketler: *Çözümü var*, *Elle müdahale gerekli* veya *Çözümü bilinmiyor*.
- Ne yapabileceğinizi Windows'un kendi açıklamasıyla birlikte gösterir.
- Önemsiz olduğu bilinen kayıtları gizler. İsterseniz yine açabilirsiniz.

### Onarımlar

*Çözümü var* etiketi yalnızca YncorKit'in çalışan bir onarımı olan sorunlarda görünür. Her onarım
önce ne yapacağını yazar, onayınızı bekler ve sonunda sonucu denetler.

- **Hata verip durmuş Windows servisleri**: yazdırma, ağ ve güncelleme servislerini yeniden başlatır. Bunu Windows'un kendi `net start` komutu yapar ve yönetici izni sorar. Ayarlar değişmez.
- **Takılmış yazdırma işleri**: 10 dakikadan uzun süredir bekleyen kendi işlerinizi kuyruktan siler. Geri alınamaz. Belgeleriniz durur.
- **Bulunamayan internet adresleri**: Windows'un adres önbelleğini temizler ve bir adresi yeniden arar.

Diğer sorunlarda YncorKit ne yapabileceğinizi açıklar.

### Diğer araçlar

Hiçbiri yönetici izni gerektirmez. Store önbelleğini Microsoft'un kendi aracı `WSReset`
temizler. Sıkı güvenlik ayarlarında bu araç için Windows izin penceresi çıkabilir.

- **İnternet hızı**: Cloudflare'in hız testi sitesini tarayıcınızda açar ve bağlantıyı yavaşlatan bilinen nedenleri bulur.
- **DNS önbelleğini temizleme** ve **kalmış proxy ayarını kapatma**. Proxy için geri al düğmesi vardır.
- **Microsoft Store**: indirme sayfasını açma veya Store önbelleğini temizleme.
- Ekran takıldığında **Dosya Gezgini'ni yeniden başlatma** veya **ekran sürücüsünü yenileme**.
- **Disk temizliği**: silinebilecekleri dosya dosya, boyutları ve seçilen toplamla gösterir.

### Disk temizliği

- Başta yalnızca geçici dosyalar ve tarayıcı önbelleği seçilidir. Gerisini siz seçersiniz.
- İndirilenler ve büyük dosyalar Geri Dönüşüm Kutusu'na gider. Kutuya sığmayan dosya yerinde kalır.
- Kullanımdaki dosyalar, taramadan sonra değişenler ve başka klasörlere giden bağlantılar atlanır.
- Windows Update önbelleği, sistem günlükleri ve eski Windows kurulumu listelenir ama temizlenmez, çünkü yönetici izni gerekir.
- Sonunda neyin silindiğini ve neyin atlandığını görürsünüz.

### Temalar

Beş hazır tema, kendi renkleriniz, cam, saydamlık, köşeler, parlama, yazı tipi, yazı
boyutu ve animasyon. Değişiklikler uygulamada ve çarkta hemen görünür.

## Görseller

Görseller 1920x1080 boyutundadır, büyük hâli için üstüne basın. Örnek veriyle ve deneme
amaçlı bir Windows'ta çekilmiştir, içlerindeki sorunlar, notlar ve resimler gerçek değildir.
Uygulama görsellerde İngilizcedir, sizde Windows dilinizle açılır.

| | |
| --- | --- |
| [![Ana sayfa](docs/gallery/home.webp)](docs/gallery/home.webp)<br>Ana sayfa | [![Windows uyarıları](docs/gallery/warnings.webp)](docs/gallery/warnings.webp)<br>Windows uyarıları |
| [![Onarımdan önce onay](docs/gallery/repair-approval.webp)](docs/gallery/repair-approval.webp)<br>Onarımdan önce onay | [![Araçlar](docs/gallery/tools.webp)](docs/gallery/tools.webp)<br>Araçlar |
| [![Çark](docs/gallery/wheel.webp)](docs/gallery/wheel.webp)<br>Çark | [![Çark Düzenleyici](docs/gallery/wheel-editor.webp)](docs/gallery/wheel-editor.webp)<br>Çark Düzenleyici |
| [![Hızlı hesap makinesi](docs/gallery/calculator.webp)](docs/gallery/calculator.webp)<br>Hızlı hesap makinesi | [![Büyük hesap makinesi](docs/gallery/calculator-panel.webp)](docs/gallery/calculator-panel.webp)<br>Büyük hesap makinesi |
| [![Döviz](docs/gallery/currency.webp)](docs/gallery/currency.webp)<br>Döviz | [![Sistem durumu](docs/gallery/system-status.webp)](docs/gallery/system-status.webp)<br>Sistem durumu |
| [![Renk seçici](docs/gallery/color-picker.webp)](docs/gallery/color-picker.webp)<br>Renk seçici | [![Renk paneli](docs/gallery/color-panel.webp)](docs/gallery/color-panel.webp)<br>Renk paneli |
| [![Notlar](docs/gallery/notes.webp)](docs/gallery/notes.webp)<br>Notlar | [![Görüntüler](docs/gallery/screenshots.webp)](docs/gallery/screenshots.webp)<br>Görüntüler |
| [![Tema & Görünüm: Rose Gold & Graphite](docs/gallery/theme.webp)](docs/gallery/theme.webp)<br>Tema & Görünüm: Rose Gold & Graphite | [![Tema & Görünüm: Cyber Neon](docs/gallery/theme-neon.webp)](docs/gallery/theme-neon.webp)<br>Tema & Görünüm: Cyber Neon |
| [![Luxury Gold & Onyx](docs/gallery/theme-gold.webp)](docs/gallery/theme-gold.webp)<br>Luxury Gold & Onyx | [![Ice (Light Glass)](docs/gallery/theme-ice.webp)](docs/gallery/theme-ice.webp)<br>Ice (Light Glass) |

## Performans

0.1.0 sürümüyle tek bir bilgisayarda ölçüldü: AMD Ryzen 5 5600X, NVIDIA GeForce
RTX 4060, 16 GB bellek, NVMe disk, Windows 11 Pro, 165 Hz'de 1920 × 1080. Başka
bilgisayarlarda sonuç farklı olur.

| | Sonuç |
| --- | --- |
| Başlatmadan pencerenin ilk görüntüsüne | 67 ms (10 açılışın ortancası, en yavaşı 330 ms) |
| Son 7 günün taranması | 160 ms (10 taramanın ortancası, en yavaşı 188 ms) |
| Kısayoldan çarkın açılış animasyonunun başlamasına | 1 ile 3 ms arası (10 açılış) |
| Çarkın bir kez açılıp kapanmasının işlemci süresi | çekirdeklere dağılmış yaklaşık 0,6 sn |
| Saatin yanında beklerken | 40 saniyede 0 ms işlemci süresi, 2 MB RAM, 52 MB ayrılmış bellek |
| Çark kullanıldıktan sonra beklerken | 34 MB RAM, 64 MB ayrılmış bellek |
| Ana pencere açıkken | 83 MB RAM, 55 MB ayrılmış bellek |
| İndirme ve program boyutu | 5,8 MB zip, 12,9 MB program |

"Ayrılmış bellek", Windows'un yalnızca YncorKit için tuttuğu bellektir. RAM sayısında
başka programlarla paylaşılan parçalar da vardır. Araç panellerinin açılma süresi ölçülmedi.

## Bilmeniz gerekenler

- **Verileriniz bilgisayarınızda kalır.** Kayıtlar bilgisayarınızda okunur ve orada kalır. Hesap, veri toplama ve reklam
yoktur. Yalnızca ayarlarınız, notlarınız, ekran görüntüleriniz, son renkler, döviz
kurları, geri al düğmesinin yedeği ve eklediğiniz eklentiler saklanır, hepsi bilgisayarınızda kalır. Bağlantı denetimi, Windows'a çevrimiçi olup olmadığını sorar ve bir
internet adresini arar.
- **Tarama yalnızca okur.** Araçlar ve onarımlar siz düğmesine basmadan başlamaz, her onarım ayrıca onayınızı bekler.
- **Temiz sonuç**, bilinen bir sorun bulunmadığı anlamına gelir. Bilgisayarın sorunsuz olduğu anlamına gelmez. YncorKit bir antivirüs değildir.
- **Yayın modu**: Tek düğme; program adlarını, ağ bilgilerini ve Windows kayıtlarını bütün
ekranlarda gizler. Bu mod kapalıyken de bağlantı ayrıntılarınız ve Windows'un
kendi kayıtları, ekranınızı başkasının görmediğini onaylamadan açılmaz.

Hız testi, Cloudflare'in kendi sitesine giden bir bağlantıdır ve Cloudflare'in
gizlilik kurallarına bağlıdır. Cloudflare'in bu projeyle bağı yoktur. Yavaşlık
nedenlerinin denetimi, bilinen üç internet adresini arar.

Döviz kurları yalnızca Döviz sekmesini açtığınızda Avrupa Merkez Bankası'ndan
indirilir. Kurlar bilgi amaçlıdır.

## Diller

YncorKit, Windows'un görüntüleme dilinde açılır: Türkçe, İngilizce, Almanca, Fransızca,
İspanyolca, Brezilya Portekizcesi, Rusça, Japonca, Basitleştirilmiş Çince veya Korece.
Başka bir dildeyse İngilizce açılır, dili Ayarlar'dan değiştirebilirsiniz.

Türkçe ve İngilizce dışındaki çevirileri henüz anadili konuşan biri kontrol etmedi.
Bir yanlış görürseniz [sorun kaydı](../../issues) açın veya düzeltme önerin. Yazılar
`locales` klasöründe, her dil için bir dosyadadır.

## Eklentiler

Disk temizliği ilk eklentidir. Eklenti, yazı ve kural taşıyan imzalı tek bir `.ynkit`
dosyasıdır, içinde program kodu bulunmaz. Eklentiler şimdilik yalnızca temizlik listesi
olabilir. Temizleyebilecekleri yerler YncorKit'in kendisinde sabittir.

YncorKit yalnızca YNCOR'un imzaladığı eklentileri kabul eder. Bu sürümde henüz imza
anahtarı yoktur, bu yüzden şimdilik yalnızca uygulamayla gelen eklentiler açılır.

## Planlananlar

Bunlar tarih verilmemiş planlardır, henüz uygulamada yoktur.

- İşlemleri riskine göre değerlendirip uyarıyı ona göre gösteren bir karar mekanizması
- Daha çok sorun ve çözüm
- İstenmeyen Microsoft özelliklerini kapatabilme
- Başlangıç uygulamalarının açılışa etkisini inceleme
- Bilgisayar performans analizi
- Kolayca eklenti üretme sistemi: uygulama içinde bir Geliştirici sayfası ve geliştirilmekte olan özel `.ynkit` eklenti biçimi
- `.ynkit` eklentisi olarak gelen ve tek tek güncellenen yeni temizlik listeleri

## Sık sorulanlar

**Sorunları nasıl çözüyorsunuz?**

Birçok kişinin yaşadığı, artık genel bir soruna dönüşmüş hataları araştırıyorum.
İnsanların bulduğu aynı veya farklı çözümleri inceleyip karşılaştırıyor, bunlardan
herkeste işe yarayabilecek genel çözümler çıkarıyorum. Her bilgisayar farklı olduğu için
bir çözüm sizde işe yaramayabilir, böyle olursa lütfen bildirin.

## Sorun bildirme

Bir [sorun kaydı](../../issues) açıp ne yaptığınızı, ne beklediğinizi ve ne olduğunu yazın.
YncorKit ve Windows sürümünüzü ekleyin. Kayıtlar ve ekran görüntüleri kişisel bilgi
içerebilir, paylaşmadan önce kontrol edin.

## Derleme

Kararlı Rust sürümü ve Visual Studio C++ derleme araçları gerekir.

```powershell
cargo run --release
cargo test --workspace
```

Zip dosyasını `scripts/release.ps1` oluşturur.

## Lisans

© 2026 YNCOR. Tam metin İngilizce olarak [LICENSE](LICENSE) dosyasındadır.

- YncorKit'i ve kodunu ücretsiz indirip kullanabilir, kendi kullanımınız için değiştirebilirsiniz.
- Aslını veya değiştirilmiş hâlini yazılı izin almadan yayınlayamaz, dağıtamaz ve satamazsınız.
- Sıfırdan kendi yazdığınız eklenti sizindir, istediğiniz gibi paylaşabilirsiniz.
- Bu depoyu GitHub'da çatallayabilir (fork), bir değişikliği veya eklentiyi buraya önermek için paylaşabilirsiniz. Önerdiğinizde YNCOR'un onu YncorKit'in parçası olarak kullanmasına, değiştirmesine ve dağıtmasına izin vermiş olursunuz.
- Başkalarına ait parçalar kendi lisanslarıyla kalır: [üçüncü taraf lisansları](THIRD-PARTY-LICENSES.txt).
