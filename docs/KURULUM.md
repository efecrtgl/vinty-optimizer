# Kurulum

## Gereksinimler

- Windows 10 (1803+) veya Windows 11, 64 bit
- Microsoft Edge WebView2 Çalışma Zamanı — Windows 11'de hazır gelir. Yoksa yükleyici küçük bir önyükleyici indirerek sessizce kurar (internet bağlantısı gerekir).

Rust, Node.js veya başka bir geliştirme aracı **gerekmez**.

## Kurulum adımları

1. [Sürümler](https://github.com/efecrtgl/vinty-optimizer/releases) sayfasından `Vinty Optimizer_x.y.z_x64-setup.exe` dosyasını indirin.
2. İsterseniz dosyanın SHA-256 özetini sürümdeki `SHA256SUMS.txt` ile karşılaştırın:
   ```powershell
   Get-FileHash ".\Vinty Optimizer_0.1.0_x64-setup.exe" -Algorithm SHA256
   ```
3. Yükleyiciyi çalıştırın. Kurulum **yönetici hakkı gerektirmez** ve yalnızca kullanıcı hesabınıza yapılır:
   - Uygulama: `%LOCALAPPDATA%\Vinty Optimizer\`
   - Başlat menüsü kısayolu: "Vinty Optimizer"

### Windows SmartScreen uyarısı

Yükleyici şu anda bir Authenticode kod imzalama sertifikasıyla imzalanmamıştır. Bu nedenle Windows SmartScreen "Windows bilgisayarınızı korudu" uyarısı gösterebilir. Dosyayı yalnızca resmi GitHub sürüm sayfasından indirdiyseniz "Ek bilgi > Yine de çalıştır" seçeneğiyle devam edebilirsiniz. (Uygulama içi güncellemeler ise ayrıca minisign imzasıyla doğrulanır; bkz. [GUNCELLEME.md](GUNCELLEME.md).)

## Taşınabilir sürüm (kurulumsuz)

Sürümdeki `Vinty.Optimizer_x.y.z_x64_tasinabilir.zip` dosyasını bir klasöre açıp `Vinty Optimizer.exe` dosyasını çalıştırın. WebView2 Çalışma Zamanı gerekir. Ayarlar ve geçmiş yine `%LOCALAPPDATA%\VintyOptimizer` içinde tutulur. Taşınabilir sürüm uygulama içinden **otomatik güncellenmez**; yeni sürümü GitHub'dan indirmeniz gerekir.

## Güncelleme

Uygulama yeni sürümleri kendisi denetler (Ayarlar > Güncellemeler). Güncellemeler sayfasından "İndir, doğrula ve kur" ile güncelleyebilirsiniz.

## Kaldırma

**Ayarlar > Uygulamalar > Yüklü uygulamalar > Vinty Optimizer > Kaldır** veya Başlat menüsündeki kaldırma kısayolunu kullanın.

Kaldırma uygulamayı ve kısayolları siler. Ayarlarınız, geçmişiniz ve **karantinadaki dosyalarınız** `%LOCALAPPDATA%\VintyOptimizer` klasöründe kalır; böylece yanlışlıkla kaldırma veri kaybına yol açmaz. Bunları da silmek isterseniz:

1. Önce uygulamada Karantina sayfasını gözden geçirin ve gerekli dosyaları geri yükleyin.
2. Ardından `%LOCALAPPDATA%\VintyOptimizer` klasörünü silin.

"Windows ile başlat" ayarı açıksa kaldırmadan önce kapatmanız önerilir; aksi halde zararsız ama geçersiz bir başlangıç kaydı kalabilir.
