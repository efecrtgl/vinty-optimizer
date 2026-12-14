# Geliştirici önbellekleri

**Bakım > Geliştirici** sayfası, yazılım projelerinde biriken ve yeniden oluşturulabilen klasörleri bulur: `node_modules`, Cargo `target`, .NET `obj`, Python sanal ortamları ve benzerleri. Ayrıca paket yöneticilerinin kullanıcı profilindeki ortak önbelleklerini ve WSL/Docker sanal disklerini raporlar.

Tarama yalnızca okur. Silme, önizleme ve onaydan sonra yapılır.

## Bir klasör ne zaman önbellek sayılır?

Yalnızca adı eşleşen bir klasör yeterli değildir. Klasörün **yanında**, ait olduğu projenin dosyası bulunmalıdır. Örneğin `target` klasörü yalnızca yanında `Cargo.toml` varsa ve içinde Cargo'nun yazdığı `CACHEDIR.TAG` dosyası bulunuyorsa Rust derleme çıktısı sayılır. Böylece kendi `build` veya `target` adlı klasörleriniz listelenmez.

| Ekosistem | Klasör | Gereken proje dosyası | Risk |
|---|---|---|---|
| Node.js | `node_modules`, `.next`, `.nuxt`, `.svelte-kit`, `.turbo`, `.parcel-cache` | `package.json` | Güvenli |
| Angular | `.angular` | `angular.json` | Güvenli |
| Rust | `target` | `Cargo.toml` ve `target\CACHEDIR.TAG` | Güvenli |
| Java / Maven | `target` | `pom.xml` | Güvenli |
| .NET | `obj` | `*.csproj`, `*.fsproj`, `*.vbproj` | Güvenli |
| .NET | `bin` | `*.csproj`, `*.fsproj`, `*.vbproj` | İncelenmeli |
| Gradle | `build`, `.gradle` | `build.gradle(.kts)`, `settings.gradle(.kts)` | Güvenli |
| Dart / Flutter | `.dart_tool`, `build` | `pubspec.yaml` | Güvenli |
| C / C++ | `build` | `CMakeLists.txt` ve `build\CMakeCache.txt` | Güvenli |
| Python | `__pycache__`, `.pytest_cache`, `.mypy_cache`, `.ruff_cache` | — (adı yeterli) | Güvenli |
| Python | `.tox` | `tox.ini` | Güvenli |
| Python | `.venv`, `venv` | `venv\pyvenv.cfg` | İncelenmeli |
| PHP | `vendor` | `composer.json` | İncelenmeli |
| Haskell, Zig, Elixir | `.stack-work`, `.zig-cache`, `_build` | `stack.yaml`, `build.zig`, `mix.exs` | Güvenli |

"İncelenmeli" öğeler varsayılan olarak seçilmez ve temizlenmeleri ek onay ister: .NET `bin` klasörü elle eklenmiş dosyalar içerebilir, sanal ortam paketleri farklı bir komutla kurulmuş olabilir, Composer `vendor` klasörü bazı projelerde depoya dahildir.

Tarama `.git`, `Windows`, `Program Files`, `AppData` ve benzeri konumlara girmez, bağlantı noktalarını (junction, sembolik bağlantı) izlemez ve en fazla 24 klasör derinliğine iner. Bulunan bir önbelleğin içine ayrıca bakılmaz; iç içe `node_modules` klasörleri üst klasörün boyutuna dahildir.

## Bayat projeler

Bir projenin **son etkinliği**, proje klasöründeki (önbellek klasörleri hariç) en yeni dosya veya klasör değişikliği ile `.git\index` dosyasının tarihidir. Son *N* günde (varsayılan 90, Ayarlar > Temizlik'ten değişir) etkinliği olmayan projeler "Bayat" olarak işaretlenir. "Bayat projelerin güvenli önbelleklerini seç" düğmesi yalnızca bu projelerdeki "Güvenli" öğeleri seçer.

Son tarama bayat projelerde 1 GB veya daha fazla önbellek bulduysa Genel Bakış'taki **Vinty önerileri** bunu gösterir.

## Genel önbellekler

npm, Yarn, pnpm, Bun, pip, uv, Cargo (indirme önbelleği, kaynaklar, git), NuGet, Go derleme önbelleği, Gradle, Maven ve Dart/Flutter pub önbellekleri. Bunlar 0.3.0'da Temizlik sayfasındaydı. Cargo indirme önbelleği ve NuGet paket klasörü çevrimdışı derlemeler için gerekli olabileceğinden "İncelenmeli" olarak işaretlidir.

## Sanal diskler (yalnızca rapor)

WSL dağıtımlarının (`HKCU\Software\Microsoft\Windows\CurrentVersion\Lxss` kaydındaki `ext4.vhdx`) ve Docker Desktop'ın sanal diskleri boyutlarıyla listelenir. Vinty bu dosyalara **asla dokunmaz**. İçlerindeki veriler silinse de `.vhdx` dosyası kendiliğinden küçülmez; sayfada önerilen adımlar `wsl --shutdown` sonrasında `Optimize-VHD` veya `diskpart compact vdisk` ve Docker için `docker system prune` kullanır.

## Temizlik

- **Silme yöntemi:** kalıcı silme (varsayılan) veya Geri Dönüşüm Kutusu. Ayarlar > Temizlik'ten ya da sayfadaki seçiciden değiştirilir. Geri Dönüşüm Kutusu on binlerce küçük dosya içeren klasörlerde yavaştır ve alan ancak kutu boşaltılınca açılır. Klasör kutuya sığmazsa Windows kalıcı silmeden önce sorar.
- **Yeniden doğrulama:** her klasör silinmeden hemen önce yeniden denetlenir. Yol yerel bir sürücüde değilse, korunan bir konumdaysa, bağlantı noktasına dönüşmüşse, projenin dışındaysa veya proje dosyası artık yoksa atlanır ve raporda gösterilir.
- 1 saatten eski bir tarama sonucuyla temizlik yapılmaz; önce yeniden taranmalıdır.
- Kilitli dosyalar (çalışan bir geliştirme sunucusu, açık bir IDE) atlanır. İlgili araçlar çalışıyorsa önizleme bunu uyarır.
- Her temizlik İşlem Geçmişi'ne "Geliştirici önbelleği" olarak kaydedilir. Kalıcı silme geri alınamaz; Geri Dönüşüm Kutusu'na taşınanlar Windows'tan geri yüklenebilir.
