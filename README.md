<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/banners/vinty-optimizer-readme-banner-dark.png">
    <img src="assets/brand/banners/vinty-optimizer-readme-banner-light.png" width="100%" alt="Vinty Optimizer: bilgisayarınızda neler olduğunu kanıtıyla görün. Açık kaynak, MIT lisanslı, Windows 10/11.">
  </picture>
</p>

<p align="center">
  <b>Türkçe</b> · <a href="README.en.md">English</a>
  &nbsp;|&nbsp;
  <a href="https://github.com/efecrtgl/vinty-optimizer/releases/latest"><b>İndir</b></a> ·
  <a href="docs/OZELLIKLER.md">Özellikler</a> ·
  <a href="docs/TEMIZLIK-GUVENLIGI.md">Temizlik güvenliği</a> ·
  <a href="ROADMAP.md">Yol haritası</a> ·
  <a href="CONTRIBUTING.md">Katkı</a>
</p>

<p align="center">
  <a href="https://github.com/efecrtgl/vinty-optimizer/actions/workflows/ci.yml"><img src="https://github.com/efecrtgl/vinty-optimizer/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/efecrtgl/vinty-optimizer/releases/latest"><img src="https://img.shields.io/github/v/release/efecrtgl/vinty-optimizer?label=s%C3%BCr%C3%BCm&color=A15F00" alt="Son sürüm"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/lisans-MIT-FFB547?labelColor=0B0B0D" alt="Lisans: MIT"></a>
  <img src="https://img.shields.io/badge/a%C3%A7%C4%B1k%20kaynak-%E2%9C%93-FFB547?labelColor=0B0B0D" alt="Açık kaynak">
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-0B0B0D" alt="Windows 10 / 11">
</p>

**Vinty Optimizer**; bilgisayarınızda neyin yer kapladığını, hangi klasörlerin büyüdüğünü, arka planda nelerin çalıştığını, Windows'un olay günlüklerine neler kaydettiğini ve neyin güvenle temizlenebileceğini **gerçek ölçümlere dayanarak** gösteren, yerel ve gizlilik odaklı bir Windows uygulamasıdır.

Modüller birbirine bağlıdır: bir sorun **ölçülür**, Vinty kanıtı ve yorumu **ayrı ayrı açıklar**, ilgili eylem **önerilir**, yapılan işlem **kaydedilir** ve mümkünse **geri alınabilir**.

> [!IMPORTANT]
> **Sıradan bir "PC temizleyici" değildir.** Abartılı performans vaatlerinde bulunmaz. RAM "temizleme", kayıt defteri temizliği, toplu servis kapatma ve sahte puanlar bilerek **yoktur**.

<p align="center">
  <img src="assets/brand/animations/vinty-optimizer-tour.gif" width="88%" alt="Vinty Optimizer ürün turu: Genel Bakış, Disk Analizi, Temizlik, Akıllı Analiz, Başlangıç ve Performans ekranları">
  <br><sub><i>Gerçek uygulama ekranları; görüntülerdeki bilgisayar adı ve değerler örnek veridir.</i></sub>
</p>

## %100 açık kaynak

Vinty Optimizer'ın **tüm kaynak kodu** bu depodadır ve [MIT lisansı](LICENSE) ile yayımlanır. Gizli bir bileşeni, ücretli bir sürümü, hesabı veya telemetrisi yoktur.

- Kodu okuyabilir, derleyebilir, değiştirebilir ve dağıtabilirsiniz.
- Yükleyiciler GitHub Actions'ta bu depodaki koddan derlenir; her sürümde `SHA256SUMS.txt` yayımlanır.
- Hata bildirimleri, öneriler ve katkılar açıktır: [CONTRIBUTING.md](CONTRIBUTING.md).

## Ekranlar

<table>
  <tr>
    <td width="50%"><img src="assets/screenshots/vinty-optimizer-overview-dark.png" alt="Genel Bakış"><br><sub><b>Genel Bakış</b>: canlı sistem özeti ve Vinty önerileri</sub></td>
    <td width="50%"><img src="assets/screenshots/vinty-optimizer-disk-dark.png" alt="Disk Analizi"><br><sub><b>Disk Analizi</b>: treemap ve dosya boyutu dağılımı</sub></td>
  </tr>
  <tr>
    <td><img src="assets/screenshots/vinty-optimizer-cleanup-dark.png" alt="Temizlik"><br><sub><b>Temizlik</b>: risk sınıfları, önizleme, karantina</sub></td>
    <td><img src="assets/screenshots/vinty-optimizer-insights-dark.png" alt="Akıllı Analiz"><br><sub><b>Akıllı Analiz</b>: ölçülen veri ve yorum ayrı</sub></td>
  </tr>
  <tr>
    <td><img src="assets/screenshots/vinty-optimizer-startup-dark.png" alt="Başlangıç"><br><sub><b>Başlangıç</b>: imza durumu ve geri alınabilir değişiklik</sub></td>
    <td><img src="assets/screenshots/vinty-optimizer-overview-light.png" alt="Açık tema"><br><sub><b>Açık tema</b></sub></td>
  </tr>
</table>

## Özellikler

| Alan | Neler yapar |
|---|---|
| **Genel Bakış** | Modüler pano: karşılama, hızlı eylemler, Vinty önerileri, donanım, canlı CPU/RAM/ağ, diskler, sistem olayları, bildirim merkezi, son işlemler. Bileşenler sıralanabilir, genişletilebilir ve gizlenebilir. |
| **Vinty önerileri** | Diskler, tarama içgörüleri, temizlik, olay günlüğü, başlangıç öğeleri, karantina ve güncellemelerden kanıta dayalı öneriler; ölçülen veri ve "Vinty yorumu" ayrı gösterilir. |
| **Disk Analizi** | Paralel ve iptal edilebilir tarama, treemap, klasör gezgini, tüm uzantılar büyükten küçüğe (uzantı başına klasörler, en büyük dosyalar ve önceki taramaya göre büyüme), erişim sorunları, anlık görüntüler. |
| **Akıllı Analiz** | Depolama içgörüleri, küçük dosya yoğunluğu, hızlı büyüyen klasörler. |
| **Dosya Yönetimi** | Gelişmiş gezgin (meta veri, imza, SHA-256/BLAKE3 özet, envanter), büyük/eski/yinelenen dosyalar, boş klasörler, klasör karşılaştırma. |
| **Temizlik** | Risk sınıflı kategoriler, dosya düzeyinde önizleme, onay, iptal, gerçek sonuç raporu, karantina modu, özel kurallar. |
| **Karantina** | Geri alınabilir taşıma; doğrulanan ve asla üzerine yazmayan geri yükleme. |
| **Geliştirici** | Projelerdeki `node_modules`, `target`, `bin`/`obj`, `.venv` ve benzeri önbellekler; bayat proje filtresi; npm, pip, Cargo, NuGet, Gradle önbellekleri; WSL/Docker sanal disk boyutu. Kalıcı silme veya Geri Dönüşüm Kutusu. |
| **Başlangıç** | Kayıt defteri ve klasör öğeleri, Authenticode imza durumu, inceleme notları, başlangıç görevleri, otomatik servisler, açılış performansı. |
| **İşlemler** | Ağaç görünümü, bağlantı sayısı, ayrıntılar, korumalı sonlandırma ve güvenli yeniden başlatma. |
| **Servisler ve Görevler** | Servis bağımlılıkları, başlat/durdur/yeniden başlat, başlangıç türü; görev ayrıntıları ve çalışma geçmişi. Kritik bileşenler korunur. |
| **Sistem Geçmişi** | Windows olay günlükleri: kategoriler, zaman çizelgesi, tekrarlayan sorunlar, olay bağlamı, TXT/CSV/JSON rapor. |
| **İşlem Geçmişi** | Önceki/yeni durum, onay ve geri alma durumu; arama, dışa aktarma, arka uçta doğrulanan geri alma. |
| **Performans ve Ağ** | Canlı geçmiş grafikleri, güç planları, bağdaştırıcılar, bağlantı testi, DNS araçları. |
| **Güncellemeler** | GitHub Releases, kararlı/ön sürüm kanalı, imza doğrulamalı aşamalı kurulum. |
| **Dil ve tema** | Türkçe (birincil), kısmi İngilizce · koyu, açık ve sistem teması. |

## Güvenlik felsefesi

- Hiçbir şey onayınız olmadan silinmez veya değiştirilmez. Her temizlikten önce ayrıntılı önizleme gösterilir.
- Bilinmeyen dosyalar asla "Güvenli" sayılmaz; "İncelenmeli" öğeler varsayılan olarak seçilmez.
- Mümkün olduğunda geri alınabilir yöntemler kullanılır: karantina, Geri Dönüşüm Kutusu, başlangıç öğesini silmeden devre dışı bırakma.
- Windows klasörü, Program Files ve sistem önyükleme dosyaları gibi korunan konumlara dokunulmaz ([docs/TEMIZLIK-GUVENLIGI.md](docs/TEMIZLIK-GUVENLIGI.md)).
- Uygulama yönetici olarak çalışmaz; yönetici hakkı gereken tek bir işlem için yalnızca o komut için Windows onayı (UAC) istenir.
- Arayüzden gelen her yol yerel sürücü yolu olarak doğrulanır; ağ yolları, `..` bölümleri ve junction ile korunan konumlara ulaşma girişimleri reddedilir.
- Arayüze yalnızca iki Tauri yeteneği verilir (`core:default`, klasör seçme penceresi). Ayrıntılar: [SECURITY.md](SECURITY.md).

## Gizlilik

- Hesap, telemetri, reklam veya izleme yoktur.
- Tarama sonuçları, dosya yolları, anlık görüntüler ve günlükler bilgisayarınızdan çıkmaz.
- İnternet yalnızca güncelleme denetimi ve sizin başlattığınız ağ tanılama testleri için kullanılır.
- Veriler `%LOCALAPPDATA%\VintyOptimizer` altında tutulur (Ivily Optimizer'dan yükseltenlerde eski `IvilyOptimizer` klasörü kullanılmaya devam eder) ve Ayarlar > Gizlilik bölümünden dışa aktarılabilir veya silinebilir.

## Performans

Arka plan servisi yoktur; canlı izleme yalnızca ilgili sayfa açıkken çalışır, pencere simge durumundayken yoklama ve animasyonlar durur. Ölçülen boşta işlemci kullanımı 0.2.0'a göre görünür pencerede **%74**, simge durumunda **%98** daha düşüktür. Yöntem ve sayılar: [docs/PERFORMANS.md](docs/PERFORMANS.md).

## Kurulum

[GitHub Releases](https://github.com/efecrtgl/vinty-optimizer/releases/latest) sayfasından `Vinty Optimizer_x.y.z_x64-setup.exe` dosyasını indirip çalıştırın. Kurmadan denemek için `Vinty.Optimizer_x.y.z_x64_tasinabilir.zip` dosyasını kullanabilirsiniz. Kurulum yönetici hakkı gerektirmez ve yalnızca kullanıcı hesabınıza yapılır. Ayrıntılar: [docs/KURULUM.md](docs/KURULUM.md).

**Sistem gereksinimleri:** Windows 10 (1803 veya üzeri) ya da Windows 11, 64 bit · Microsoft Edge WebView2 Çalışma Zamanı (Windows 11'de hazır gelir; yoksa kurulum sırasında indirilir) · yaklaşık 30 MB disk alanı.

> [!NOTE]
> **Ivily Optimizer 0.2.0 kullanıyorsanız:** proje 0.3.0 ile **Vinty Optimizer** adını aldı ve depo `efecrtgl/vinty-optimizer` adresine taşındı. 0.2.0'ın güncelleyicisi yalnızca eski depo adresinden gelen paketleri kabul ettiği için bu geçiş **bir kez elle** yapılmalıdır: yeni yükleyiciyi indirip çalıştırın. Yükleyici eski programı, kısayolları ve başlangıç kaydını kaldırır; ayarlarınız, geçmişiniz ve karantinadaki dosyalarınız korunur. Sonraki güncellemeler yine uygulama içinden gelir.
>
> Yükleyici Authenticode ile imzalı olmadığı için Windows SmartScreen uyarı gösterebilir ("Ek bilgi" > "Yine de çalıştır"). Dosyanın özetini sürümdeki `SHA256SUMS.txt` ile karşılaştırabilirsiniz.

## Kullanım

1. **Disk Analizi** sayfasında bir sürücü seçip taramayı başlatın. Sonuçlar Akıllı Analiz ve Dosya Yönetimi sayfalarında da kullanılır.
2. **Temizlik** sayfasında taramayı başlatın, öğeleri ve açıklamalarını inceleyin, önizlemeyi onaylayın.
3. Büyüme takibi için aynı konumu zaman içinde yeniden tarayın; **Akıllı Analiz > Hızlı büyüyen klasörler** ve **Geçmiş > Anlık görüntüler** karşılaştırma sunar.

Ayrıntılı özellik açıklamaları: [docs/OZELLIKLER.md](docs/OZELLIKLER.md).

## Mimari

```
Svelte 5 arayüzü (düz JavaScript)   pages · lib/components · lib/state · Vinty önerileri · api.js
            │  invoke / olaylar
Rust çekirdeği (Tauri 2)            commands → scan · files · cleanup · quarantine · snapshots ·
                                    oplog · sysmgmt (startup, services, tasks, events, signature…)
                                    · monitor · jobs · db · ecosystem (IEP)
```

Arayüz Svelte 5 ile **düz JavaScript** kullanılarak yazılmıştır; grafikler ek kitaplık olmadan SVG/HTML ile çizilir. Arka uç Rust ve Tauri 2, veri deposu SQLite'tır. Ayrıntılar: [docs/MIMARI.md](docs/MIMARI.md).

## Geliştirme ve derleme

**Gereksinimler:** Rust (stable, en az 1.85) · Node.js 20+ · Visual Studio C++ Build Tools · WebView2.

```powershell
git clone https://github.com/efecrtgl/vinty-optimizer.git
cd vinty-optimizer
npm install
npm run tauri dev      # geliştirme modu
npm run check          # ESLint
npm test               # arayüz testleri (Vitest)
cd src-tauri; cargo test; cd ..
npm run tauri build    # üretim derlemesi (NSIS yükleyici)
```

Ayrıntılar: [docs/DERLEME.md](docs/DERLEME.md), [docs/GELISTIRME.md](docs/GELISTIRME.md). Güncelleme sistemi: [docs/GUNCELLEME.md](docs/GUNCELLEME.md) · sürüm yayımlama: [docs/SURUM-YAYINLAMA.md](docs/SURUM-YAYINLAMA.md).

## Dokümantasyon

| Kullanım | Teknik |
|---|---|
| [Kurulum ve kaldırma](docs/KURULUM.md) | [Kaynak koddan derleme](docs/DERLEME.md) |
| [Özelliklerin ayrıntılı açıklaması](docs/OZELLIKLER.md) | [Geliştirme ortamı, testler, kod düzeni](docs/GELISTIRME.md) |
| [Olay günlüğü analizi ve Vinty önerileri](docs/SISTEM-GECMISI.md) | [Mimari ve teknoloji kararları](docs/MIMARI.md) |
| [Temizlik kategorileri ve güvenlik sınırları](docs/TEMIZLIK-GUVENLIGI.md) | [Tarama motoru](docs/TARAMA-MOTORU.md) |
| [Anlık görüntüler ve büyüme analizi](docs/ANLIK-GORUNTULER.md) | [Performans ölçümleri](docs/PERFORMANS.md) |
| [Geliştirici önbellekleri](docs/GELISTIRICI-ONBELLEKLERI.md) | |
| [Karantina ve geri yükleme](docs/KARANTINA.md) | [Yerel Entegrasyon Protokolü (IEP)](docs/IEP.md) |
| [Veri, yedekler ve kurtarma](docs/VERI-VE-KURTARMA.md) | [Tasarım sistemi](docs/TASARIM-SISTEMI.md) |
| [Güncelleme sistemi](docs/GUNCELLEME.md) | [Marka kimliği](docs/MARKA.md) |
| [Sorun giderme](docs/SORUN-GIDERME.md) | [Sürüm yayımlama süreci](docs/SURUM-YAYINLAMA.md) |
| [Güvenlik politikası](SECURITY.md) | [Katkı rehberi](CONTRIBUTING.md) · [Değişiklik günlüğü](CHANGELOG.md) |

## Marka

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/animations/vinty-optimizer-logo-dark.gif">
    <img src="assets/brand/animations/vinty-optimizer-logo-light.gif" width="60%" alt="Vinty | Optimizer logo animasyonu">
  </picture>
</p>

**Vinty**'nin işareti **Odak**'tır: iki kollu bir V ve ondan kopan sinyal noktası; binlerce ölçümden çıkan tek net içgörü. Nokta her zaman **Insight Amber** (`#FFB547`) rengindedir. Ürün adı **Vinty | Optimizer** biçiminde yazılır. Logolar, simgeler, banner'lar, sosyal medya görselleri, mockup'lar ve kullanım kuralları: [`assets/brand/`](assets/brand/README.md) · [docs/MARKA.md](docs/MARKA.md).

## Geliştirici

**efecrtgl**: [github.com/efecrtgl](https://github.com/efecrtgl) · Proje deposu: [github.com/efecrtgl/vinty-optimizer](https://github.com/efecrtgl/vinty-optimizer)

## Lisans

[MIT](LICENSE). Özgürce kullanın, değiştirin ve paylaşın. Logodaki yazılar Inter yazı tipinden (SIL Open Font License 1.1) vektöre çevrilmiştir.
