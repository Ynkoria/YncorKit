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
<p align="center">Araçlarınız imlecinizin yanında açılır. Windows sorunları sade bir dille anlatılır.<br>Tek küçük uygulama, bilgisayarınızdan kendiliğinden hiçbir şey çıkmaz.</p>
<p align="center"><a href="https://apps.microsoft.com/detail/9n724qmzvxpf"><b>Microsoft Store'dan alın</b></a> · <a href="../../releases"><b>Zip dosyasını indirin</b></a></p>
<p align="center"><a href="README.md">English</a> · <b>Türkçe</b></p>

<p align="center"><img src="docs/wheel-open-tr.webp" width="440" alt="İmlecin çevresinde açılan araç çarkı"></p>

![Örnek verilerle YncorKit ana sayfası](docs/gallery/tr/home.webp)

<sub>Görseller sanal makinede, uydurma sorunlar ve örnek dosyalarla çekildi. İçlerindeki sayılar YncorKit'in ölçümü değildir.</sub>

## Farkı ne?

| | |
| --- | --- |
| **Araçlar size gelir** | Tek kısayol, imlecinizin çevresinde bir çark açar: not, hesap makinesi, renk seçici, cetvel, ekran görüntüsü, video kaydı ve daha fazlası. Üzerinde ne olacağını siz seçersiniz. |
| **Hata kodu yerine sade sözler** | YncorKit, Windows'un zaten tuttuğu kayıtları okur ve 10 dilde açıklar. Bir çözüm bilmiyorsa bunu da söyler. |
| **Önce riski görürsünüz** | Bir şeyi değiştirmeden önce 0 ile 100 arasında bir puan, nedenlerini, en kötü ne olabileceğini ve geri alınıp alınamayacağını gösterir. |
| **Her uygulamanın sesi ayrı dosyada** | Ekranı kaydederken oyunu, sohbeti ve kendi sesinizi ayrı tutun, sonradan her birini ayrı ayarlayın. |
| **Kod yazmadan kendi otomasyonlarınız** | Hazır parçaları birbirine takın, yaparken risk puanını görün, tek bir dosyaya dokunmadan sonucu deneyin. |
| **Kendi hatasına da hazırlıklı** | Çökerse hassas özelliklerini kapatarak açılır, hangilerini kapattığını yazar ve son sağlam ayarlara dönebilir. |
| **Küçük ve Windows'a özel** | [Rust](https://www.rust-lang.org) ve [GPUI](https://www.gpui.rs) ile yazılmış 13,8 MB'lık tek program. İçinde ayrı bir internet tarayıcısı taşımaz. Hesap, reklam ve kullanım takibi yok. |

## İçindekiler

[İndirme](#indirme) · [Araç çarkı](#araç-çarkı) · [Windows sorunları](#windows-sorunları) · [Risk puanı](#risk-puanı) · [Video](#video) · [Geliştirici modu](#geliştirici-modu) · [Performans ve başlangıç](#performans-ve-başlangıç) · [Temizlik ve araçlar](#temizlik-ve-diğer-araçlar) · [Güvenlik ağı](#bir-şey-ters-giderse) · [Ölçümler](#ölçümler) · [Gizlilik](#gizlilik) · [Lisans](#lisans)

## İndirme

| | Microsoft Store | GitHub'dan zip |
| --- | --- | --- |
| Nerede | [Store sayfası](https://apps.microsoft.com/detail/9n724qmzvxpf) | [Releases](../../releases) |
| Windows | 64 bit Windows 11 | 64 bit Windows 10 veya 11 (Windows 10'da denenmedi) |
| Kurulum | Store'dan kurulur ve güncellenir | Kurulum gerekmez: klasöre çıkarıp `YncorKit.exe` dosyasını açın |
| İmza | Microsoft imzalar | İmzasızdır, Windows SmartScreen uyarısı gösterebilir |
| Fark | Durmuş Windows servislerini başlatmaz ve proxy ayarını kapatmaz, yapılacak adımları gösterir. | Bütün onarımlar vardır |

Microsoft her sürümü incelediği için yeni sürüm Store'a GitHub'dan sonra gelebilir.

## Neden YncorKit?

Kız arkadaşımın bilgisayarına sürekli uzaktan bağlanıp sorunlarını çözüyordum. Ben bundan
keyif alıyordum ama o her seferinde biraz utanıyordu. Zamanında aynı şeyleri ben de
yaşadığım için onu iyi anlıyordum.

Kimse bilgisayarı bozulduğunda yardım istemekten çekinmesin istedim. Ben de bilgisayarı
hızlı kullanırken elimin altında duracak araçlar arıyordum. YncorKit böyle ortaya çıktı.

## Araç çarkı

YncorKit saatin yanında bekler. **Alt + Mouse 5** veya **Alt + Shift + Space**, çarkı
imlecin çevresinde açar. Dilimlerini, sırasını, renklerini, kısayolunu ve açılış
animasyonunu seçebilir, boyutunu %60 ile %200 arasında ayarlayabilirsiniz. Çark hiçbir
onarımı kendiliğinden başlatmaz, gerçek tam ekran bir oyun açıkken de açılmaz.

[![Çark](docs/gallery/tr/wheel.webp)](docs/gallery/tr/wheel.webp)

| Araç | Tam olarak ne yapar? |
| --- | --- |
| **Hızlı Not** | Yazdığınızı o günün altına kaydeder. Enter kaydeder, Shift + Enter alt satıra geçer. |
| **Hesap Makinesi** | Yazdığınız işlemi hesaplar, örneğin `1250 x 3 + 20%`. Shift + Enter; bilimsel işlemler, birimler, döviz ve son işlemlerle büyük bir panel açar. Ekrandaki bir işlemin üzerini sürükleyince onu da okuyabilir. Çok küçük veya alışılmadık yazıları okuyamayabilir. |
| **Birim Çevirici** | Uzunluk, ağırlık, sıcaklık, alan, hacim, hız, dosya boyutu ve süre. |
| **Renk Seçici** | İmlecin altındaki rengi HEX, RGB veya HSL olarak kopyalar. İnce bir şerit son renkleri tutar; tonları, uyumlu renkleri, palet oluşturucuyu ve yazının o renkte ne kadar okunduğunu gösterir. |
| **Ekran Görüntüsü** | Seçtiğiniz alanı kaydeder, kopyalar veya ikisini birden yapar. Enter bütün ekranı alır. |
| **Ekran Kaydı** | Ana pencereyi açmadan video başlatır ve bitirir. |
| **Ekran Cetveli** | Beş ölçme yolu: üzerine geldiğiniz şeyin boyutu, çizgi, alan, iki şeyin arasındaki boşluk ve açı. Ok tuşları bir piksel oynatır. |
| **Pano Geçmişi** | Kopyaladığınız son 20 yazıyı tutar. Siz açana kadar kapalıdır, diske yazılmaz ve YncorKit kapanınca silinir. Kopyaladığınız parolalar da görünebilir. |
| **Kronometre** | Tur sayar, çark kapansa da saymayı sürdürür. |
| **Medya Kontrol** | Açık oynatıcılarda oynatır, duraklatır ve parça değiştirir. Ekranda istediğiniz yere sabitlenebilir. |
| **Ses Kontrol** | Windows'un ve ses kullanan her programın sesini ayarlar. |
| **Parlaklık** | Dahili ekranın ve izin veren monitörlerin parlaklığını değiştirir. |
| **Sistem Durumu** | İşlemci, bellek, disk, pil, internet kullanımı ve Windows'un verdiği sıcaklıklar. YncorKit daha fazlasını okumak için sürücü kurmaz. |

Hızlı tarama, hız testi, disk temizliği, uyarılar, geçmiş, internet araçları ve kendi
modlarınız da çarka eklenebilir. Her aracın Çark Düzenleyici sayfasında kendi ayarları vardır.

| Çark Düzenleyici | Büyük hesap makinesi |
| --- | --- |
| [![Çark Düzenleyici](docs/gallery/tr/wheel-editor.webp)](docs/gallery/tr/wheel-editor.webp) | [![Büyük hesap makinesi](docs/gallery/tr/calculator-panel.webp)](docs/gallery/tr/calculator-panel.webp) |

## Windows sorunları

Windows hatalarını Olay Görüntüleyicisi'ne yazar. Oraya az kişi bakar, bakanların çoğu da
yazılanı anlamaz. YncorKit bu kayıtları okur, önemli olanları ayırır ve açıklar.

- **Ne okur:** Son 7 günün, son 30 günün veya bütün sistem, program ve yazdırma kayıtlarını.
- **O an neyi denetler:** İnternet bağlantısı, önemli servisler, aygıtlar, güvenlik, yazdırma kuyruğu, boş disk alanı ve Windows sürümü.
- **Ne gösterir:** Her sonuç *Çözümü var*, *Elle müdahale gerekli* veya *Çözümü bilinmiyor* diye etiketlenir. Yanında yapabileceğiniz adımlar ve Windows'un kendi açıklaması bulunur.
- **Neyi göstermez:** Önemsiz olduğu bilinen kayıtlar gizlenir. İsterseniz yine açabilirsiniz.

Sorun listesinde her biri 10 dilde yazılmış 191 kayıt var. Çoğu **sizin** ne yapabileceğinizi
anlatır. *Çözümü var* etiketi yalnızca YncorKit'in çalışan bir onarımı olan sorunlarda görünür:

| Onarım | Ne yapar? | Neye dokunmaz? |
| --- | --- | --- |
| **Durmuş servisleri başlatma** | Hata verip durmuş yazdırma, ağ veya güncelleme servislerini başlatır. Bunu Windows'un kendi `net start` komutu yapar ve yönetici izni sorar. | Servis ayarları |
| **Takılmış yazdırma işlerini silme** | 10 dakikadan uzun süredir bekleyen kendi işlerinizi kuyruktan siler. Geri alınamaz. | Belgeleriniz |
| **İnternet adreslerini yeniden bulma** | Windows'un adres önbelleğini temizler ve bir adresi yeniden arar. | Diğer ağ ayarları |

Tarama yalnızca okur. Her onarım ne yapacağını yazar, onayınızı bekler ve sonunda sonucu
denetler.

| Windows uyarıları | Onarımdan önce onay |
| --- | --- |
| [![Windows uyarıları](docs/gallery/tr/warnings.webp)](docs/gallery/tr/warnings.webp) | [![Onarımdan önce onay](docs/gallery/tr/repair-approval.webp)](docs/gallery/tr/repair-approval.webp) |

## Risk puanı

Onarımlar, bir şeyi değiştiren araçlar, temizlik ve kendi modlarınız aynı ölçekle puanlanır.
Puanı en riskli adım belirler. Geri alınamaması, yönetici izni istemesi, kendi dosyalarınıza
dokunması veya taramada disk sorunu bulunması puanı artırır.

![Her işlem türünün puanı: okuma 0, Windows'un kendi dosyalarını değiştirme 100](docs/charts/risk-tr.png)

- **Düşük ve orta:** Düğmesine basınca çalışır. Onarımlar ve temizlik önce bir kez daha sorar.
- **Yüksek:** Okuduğunuzu ayrıca işaretlemeniz gerekir.
- **100, Windows'un kendi dosyalarını değiştirme:** Kim isterse istesin YncorKit yapmaz.

Puan, neyin ters gidebileceğine dair kendi tahminimizdir. Düşük puan bir söz değildir.

[![Risk Değerlendirmesi penceresi](docs/gallery/tr/risk.webp)](docs/gallery/tr/risk.webp)

## Video

**Kaydetme**

- Tüm ekran, tek bir pencere veya seçtiğiniz alan. Tek pencere kaydederken önüne gelen diğer pencereler görüntüye girmez.
- 480p, 720p, 1080p veya 2K (2560 × 1440), ekran kartınıza göre saniyede en çok 120 kare. Görüntü yapay olarak büyütülmez: ekran veya pencere seçtiğinizden küçükse gerçek boyutunda kaydedilir ve sayfada bu yazar.
- AV1, H.265 veya H.264. Ekran kartınızda en az yer kaplayanı YncorKit seçer, isterseniz siz seçersiniz.
- **Ses istediğiniz gibi:** Hepsi birlikte, yalnızca öndeki uygulama veya ayrı ayrı. Ayrı ayrı seçilince sesi çıkan her programın kendi dosyası ve kendi düzeyi olur. Mikrofonunuz her zaman ayrıca saklanır.
- Köşede kamera, tıklamalarda halka, geri sayım, duraklatma ve her programda çalışan kısayollar: Ctrl + Alt + R başlatır ve bitirir, Ctrl + Alt + P duraklatır.
- **Anlık tekrar:** Açtıktan sonra Ctrl + Alt + S son 15, 30, 60 veya 120 saniyeyi kaydeder. Eskiyen anlar silinir.
- Disk dolmak üzereyse kayıt durur ve saklanır.

![Bir dakikalık videonun kapladığı yer. Aynı kalitede 1080p 60 kare: AV1 ile 60 MB, H.264 ile 83 MB. AV1 ile 2K: 60 karede 80 MB, 120 karede 128 MB](docs/charts/video-tr.png)

Siz başlatmadan hiçbir şey kaydedilmez. Mikrofon ve kamera siz açana kadar kapalıdır.

**Düzenleme**

- Videoda kare kare ilerleyin, bölün, kısaltın, parçaların sırasını değiştirin, birden fazla videoyu birleştirin.
- Hızı %25 ile %400 arasında ayarlayın, görüntüyü kırpın, her parçanın sesini ayrı ayarlayın.
- İstediğiniz kareyi görüntü olarak kaydedin.
- İlk videonuz hiç değişmez. Sonuç yeni bir video olarak kaydedilir.

| Video Kaydet | Video Düzenleyici |
| --- | --- |
| [![Video Kaydet](docs/gallery/tr/recorder.webp)](docs/gallery/tr/recorder.webp) | [![Video Düzenleyici](docs/gallery/tr/editor.webp)](docs/gallery/tr/editor.webp) |

## Geliştirici modu

Ayarlar'dan açınca, parçaları birbirine takarak küçük otomasyonlar ("mod") yaptığınız bir
sayfa gelir. Kod yazmak gerekmez.

**Örnek:** *İndirilenler'e dosya gelince* → *eğer resimse* → *Resimler'e taşı* → *bildirim göster*.

- **21 parça.** Çarktan, kısayoldan, saat gelince, yeni dosya gelince veya pil azalınca başlar. Eğer, Tekrarla, Bekle ve Bana sor ile karar verir. Sonra bir şey gösterir, sesi değiştirir, program açar ya da dosya taşır, kopyalar, adlandırır veya Geri Dönüşüm'e gönderir.
- **Canlı risk puanı.** Eklediğiniz her parçayla değişir.
- **Önce dene.** Hiçbir dosyaya dokunmadan ne olacağını gösterir.
- **Dosyaları geri al.** Son çalışmada taşınan veya adı değişen dosyalar eski yerine dönebilir.
- **Yüksek riskli mod hep sorar.** Açık olsa bile her çalışmadan önce onayınızı ister.
- Üç hazır örnek: İndirilenleri düzenle, Odak zamanı ve Pil bekçisi.

Modlar yalnızca YncorKit açıkken ve yalnızca sizin bilgisayarınızda çalışır.

[![Mod yapımı](docs/gallery/tr/developer.webp)](docs/gallery/tr/developer.webp)

## Performans ve başlangıç

**Performans analizi** bilgisayarı birkaç saniye ölçer ve şu an neyin yavaşlatabileceğini
söyler: işlemci, bellek, diskin meşguliyeti, boş yer, disk türü, güç tasarrufu, son yeniden
başlatmadan beri geçen süre ve Windows ile açılan programlar. En çok kullanan üç programı da
yazar. Hiçbir ayarı değiştirmez.

**Başlangıç uygulamaları**, Windows ile açılan programları, şu an ne kadar kaynak
kullandıklarını ve tahmini etkilerini gösterir. Kapatma işi Windows'un kendi ayarlarında
yapılır, oraya tek düğmeyle geçilir.

| Performans analizi | Başlangıç uygulamaları |
| --- | --- |
| [![Performans analizi](docs/gallery/tr/performance.webp)](docs/gallery/tr/performance.webp) | [![Başlangıç uygulamaları](docs/gallery/tr/startup.webp)](docs/gallery/tr/startup.webp) |

## Temizlik ve diğer araçlar

**Disk temizliği**, silinebilecekleri dosya dosya, boyutları ve seçilen toplamla gösterir.

- Başta yalnızca geçici dosyalar ve tarayıcı önbelleği seçilidir. Gerisini siz seçersiniz.
- İndirilenler ve büyük dosyalar Geri Dönüşüm Kutusu'na gider. Kutuya sığmayan dosya yerinde kalır.
- Kullanımdaki dosyalar, taramadan sonra değişenler ve başka klasörlere giden bağlantılar atlanır.
- Windows Update önbelleği, sistem günlükleri ve eski Windows kurulumu listelenir ama hiç temizlenmez.
- Sonunda neyin silindiğini ve neyin atlandığını görürsünüz.

| Araç | Tam olarak ne yapar? |
| --- | --- |
| **İnternet Hızı** | Cloudflare'in hız testini tarayıcınızda açar ve bağlantıyı yavaşlatan nedenleri arar: zayıf Wi-Fi, yavaş bant veya kablo, VPN, proxy, geç bulunan adresler veya geç yanıt veren modem. |
| **DNS Önbelleği** | Eski adres kayıtlarını siler. Windows bunları yeniden oluşturur. |
| **Proxy Kapatıcı** | Bir programdan kalmış proxy ayarını kapatır, geri al düğmesi vardır. Store sürümünde yoktur. |
| **Microsoft Store** | İndirme sayfasını açar veya önbelleğini Microsoft'un kendi aracı `WSReset` ile temizler. |
| **Dosya Gezgini** | Görev çubuğu veya klasörler takıldığında yeniden başlatır. |
| **Ekran Sürücüsü** | Görüntü takıldığında yeniler. |

Hiçbiri yönetici izni gerektirmez. Sıkı güvenlik ayarlarında `WSReset` için Windows yine de sorabilir.

**Kaydedilenler**; notlarınızı, görüntülerinizi ve videolarınızı tek kütüphanede toplar.
**Tema & Görünüm** beş hazır tema ile kendi renklerinizi, camı, saydamlığı, köşeleri,
parlamayı, yazı tipini, yazı boyutunu ve animasyonu sunar.

| Araçlar | Tema & Görünüm |
| --- | --- |
| [![Araçlar](docs/gallery/tr/tools.webp)](docs/gallery/tr/tools.webp) | [![Tema & Görünüm](docs/gallery/tr/theme.webp)](docs/gallery/tr/theme.webp) |

## Bir şey ters giderse

- **Çökme koruyucusu.** YncorKit beklenmedik şekilde kapanırsa hassas özellikleri kapalı olarak yeniden açılır (modlar, sabitlenmiş medya paneli ve neden oysa çark). Kapattıklarını listeler, isterseniz yeniden açarsınız.
- **Güvenli mod.** Açarken Shift tuşunu basılı tutun. Onarımlar, temizlik, video ve modlar kapalı kalır, ayarlarınız durur.
- **Ayar yedekleri.** YncorKit kendi ayarlarını yeni sürümden önce, hassas bir özellik açılmadan önce ve sorunsuz çalıştıktan sonra yedekler.
- **Okuyabileceğiniz hata raporu.** Hata kodu, özellik ve sürümlerden oluşan birkaç satır. Dosya adı ve kullanıcı adı içermez. Kendiliğinden gönderilmez: siz kopyalar, [sorun kaydına](../../issues) yapıştırıp yapıştırmayacağınıza siz karar verirsiniz.

## Ölçümler

0.2.0 sürümüyle tek bir bilgisayarda ölçüldü: AMD Ryzen 5 5600X, NVIDIA GeForce RTX 4060,
16 GB bellek, Windows 11 Pro. Pencere gösterilmeyen ayrı bir masaüstünde açıldı, gerçek
ekrandaki sayılar biraz farklı olabilir. Başka bilgisayarlarda sonuç farklı olur.

| | Sonuç |
| --- | --- |
| Başlatmadan pencerenin görünmesine | 96 ms (16 açılışın ortancası, en yavaşı 104 ms) |
| Açılışın ilk 3 saniyesindeki işlemci süresi | 1,1 sn, çekirdeklere dağılmış |
| Pencere açık ve boştayken bellek | 25 MB kullanılan, 80 MB ayrılmış |
| Pencere kapalı, saatin yanındayken bellek | 3,4 MB kullanılan, 80 MB ayrılmış |
| Pencere kapalıyken işlemci | tek çekirdeğin en çok %0,1'i |
| Program boyutu | 13,8 MB |

![YncorKit 0.2.0'ın açılış süresi ve belleği, sayılar yukarıdaki tabloda](docs/charts/speed-tr.png)

**0.1.0'a göre:** Pencere pratikte aynı sürede açılıyor (92,5 ms'ye karşı 95,8 ms). Özellikleri
arttığı için 0.2.0 açılışta daha çok işlemci süresi kullanıyor (0,7 yerine 1,1 sn) ve daha çok
bellek ayırıyor (51 yerine 80 MB). İki sürüm aynı oturumda, aynı yöntemle ölçüldü.

"Kullanılan", Görev Yöneticisi'nin gösterdiği bellektir. "Ayrılmış", Windows'un gerekirse diye
YncorKit için tuttuğu belleğin tamamıdır. Çark, tarama ve video kaydı bu ölçüme dahil değildir.

Kendi bilgisayarınızda da bakabilirsiniz: Ayarlar > Genel > YncorKit'in kullanımı, belleğini
ve işlemci kullanımını canlı gösterir.

## Henüz denenmeyenler

Windows 10, birden fazla ekran, oyun üstünde çark ve Türkçe ile İngilizce dışındaki
çeviriler. Videoda gerçek oyun kaydı ve gerçek 2K ekran denenmedi. Mikrofon son
değişikliklerden sonra yeniden denenmedi. Tüm ekran kaydı yalnızca sanal makinede, neredeyse
hareketsiz bir görüntüyle ve duyulur ses olmadan denendi. Disk temizliğinde silme ve gerçek
onarımlar bu sürümde yeniden denenmedi. Birini denerseniz nasıl gittiğini [sorun kaydına](../../issues) yazmanız çok işe yarar.

## Gizlilik

- **Verileriniz bilgisayarınızda kalır.** Hesap, kullanım takibi ve reklam yoktur. Ayarlarınız ve yedekleri, notlarınız, ekran görüntüleriniz, videolarınız, son renkler, döviz kurları, geri al düğmesinin yedeği, uygulamanın kendi hatalarının küçük kaydı ile eklediğiniz mod ve eklentiler saklanır. Hiçbir şey kendiliğinden gönderilmez.
- **İnterneti ne zaman kullanır:** Bağlantı denetimi Windows'a çevrimiçi olup olmadığını sorar ve bir adresi arar. Yavaşlık denetimi bilinen üç adresi arar. Döviz kurları yalnızca Döviz sekmesini açtığınızda Avrupa Merkez Bankası'ndan indirilir ve bilgi amaçlıdır. Hız testi Cloudflare'in kendi sitesidir ve onun gizlilik kurallarına bağlıdır. Cloudflare'in bu projeyle bağı yoktur.
- **Yayın modu.** Tek düğme; program adlarını, ağ bilgilerini ve Windows kayıtlarını bütün ekranlarda gizler. Kapalıyken de bağlantı ayrıntılarınız ve Windows'un kendi kayıtları, ekranınızı başkasının görmediğini onaylamadan açılmaz.
- **Temiz sonuç**, bilinen bir sorun bulunmadığı anlamına gelir. Bilgisayarın sorunsuz olduğu anlamına gelmez. YncorKit bir antivirüs değildir.

[![Yayın modu](docs/gallery/tr/streaming.webp)](docs/gallery/tr/streaming.webp)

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

- Daha çok sorun ve çözüm
- İstenmeyen Microsoft özelliklerini kapatabilme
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

## Görseller hakkında

Büyük hâli için görselin üstüne basın. Örnek veriyle ve deneme
amaçlı bir Windows'ta çekilmiştir. İçlerindeki sorunlar, notlar ve dosyalar gerçek değildir.

## Derleme

Kararlı Rust sürümü ve Visual Studio C++ derleme araçları gerekir.

```powershell
cargo run --release
cargo test --workspace
```

Zip dosyasını `scripts/release.ps1` oluşturur. Klasörlerin listesi [İngilizce sayfadadır](README.md#build).

## Lisans

© 2026 YNCOR. Tam metin İngilizce olarak [LICENSE](LICENSE) dosyasındadır.

- YncorKit'i ve kodunu ücretsiz indirip kullanabilir, kendi kullanımınız için değiştirebilirsiniz.
- Aslını veya değiştirilmiş hâlini yazılı izin almadan yayınlayamaz, dağıtamaz ve satamazsınız.
- Sıfırdan kendi yazdığınız eklenti sizindir, istediğiniz gibi paylaşabilirsiniz.
- Bu depoyu GitHub'da çatallayabilir (fork), bir değişikliği veya eklentiyi buraya önermek için paylaşabilirsiniz. Önerdiğinizde YNCOR'un onu YncorKit'in parçası olarak kullanmasına, değiştirmesine ve dağıtmasına izin vermiş olursunuz.
- Başkalarına ait parçalar kendi lisanslarıyla kalır: [üçüncü taraf lisansları](THIRD-PARTY-LICENSES.txt).
