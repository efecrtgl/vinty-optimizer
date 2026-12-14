# Vinty marka varlıkları

<p align="center"><img src="vinty-brand-sheet.png" width="100%" alt="Vinty marka sayfası: logo, uygulama simgesi, renkler ve yazı tipi"></p>

**Vinty** bir ürün ailesinin adıdır; **Vinty | Optimizer** bu ailenin ilk ürünüdür. Tüm geometri `src/lib/brand.js` dosyasından gelir. Kullanım kuralları ve gerekçeler için [docs/MARKA.md](../../docs/MARKA.md) belgesine bakın.

Bu klasördeki her şey projeyle birlikte [MIT lisansı](../../LICENSE) altında yayımlanır. Vinty adını ve işaretini projeyi tanıtmak, ona bağlantı vermek veya onu anlatmak için kullanabilirsiniz; projenin bir çatalını Vinty adıyla dağıtıyorsanız resmi sürümle karıştırılmayacak şekilde adlandırın.

## Logo (`logo/`)

| Dosya | Kullanım |
|---|---|
| `vinty-mark-on-dark.svg` · `vinty-mark-on-light.svg` | **Odak** işareti, renkli nokta |
| `vinty-mark-white.svg` · `vinty-mark-black.svg` | Tek renk işaret (baskı, kabartma, damga) |
| `vinty-logo-*.svg` | Vinty logosu: işaret + "Vinty" (marka ailesi) |
| `vinty-optimizer-lockup-*.svg` | Ürün logosu: **Vinty \| Optimizer** |
| `png/` | Aynı logoların saydam zeminli PNG çıktıları |

`on-dark` / `on-light` sürümleri zemine göre renk ayarlıdır; `white` / `black` sürümleri tamamen tek renktir.

## Uygulama simgesi (`icons/`)

| Dosya | Kullanım |
|---|---|
| `vinty-optimizer-app-icon.svg` | Ana simge (48 px ve üzeri) |
| `vinty-optimizer-app-icon-small.svg` | Küçük boyutlar için kalın çizgili optik sürüm (16–32 px) |
| `vinty-optimizer-app-icon-light.svg` | Açık zemin sürümü |
| `vinty-optimizer.ico` | Windows ICO (16–256 px; küçük boyutlar optik sürümden) |
| `png/` | 16, 24, 32, 48, 64, 128, 256, 512, 1024 px PNG |

Uygulamanın kendi simgeleri `src-tauri/icons/` altındadır ve aynı kaynaktan üretilir.

## Banner'lar (`banners/`)

| Dosya | Boyut | Kullanım |
|---|---|---|
| `vinty-optimizer-readme-banner-dark.png` · `-light.png` | 1600×560 | README başlığı (GitHub temasına göre seçilir) |
| `vinty-optimizer-github-social-preview.png` | 1280×640 | GitHub > Settings > Social preview |

## Sosyal medya (`social/`)

| Dosya | Boyut | Kullanım |
|---|---|---|
| `vinty-optimizer-linkedin-cover.png` | 1584×396 | LinkedIn profil kapağı |
| `vinty-optimizer-linkedin-post-1200x627.png` | 1200×627 | LinkedIn gönderisi / bağlantı görseli, Projeler bölümü |
| `vinty-optimizer-linkedin-post-1080x1080.png` | 1080×1080 | Kare gönderi (LinkedIn, Instagram) |
| `vinty-optimizer-linkedin-post-1080x1350.png` | 1080×1350 | Dikey gönderi (mobil akış) |
| [`LINKEDIN.md`](social/LINKEDIN.md) | | Gönderi ve Projeler bölümü metinleri (TR/EN) |

## Mockup'lar (`mockups/`)

| Dosya | Boyut | İçerik |
|---|---|---|
| `vinty-optimizer-mockup-laptop.png` | 2400×1500 | Dizüstü bilgisayarda Genel Bakış |
| `vinty-optimizer-mockup-windows.png` | 2400×1500 | Disk Analizi, Temizlik ve Akıllı Analiz pencereleri |
| `vinty-optimizer-mockup-light.png` | 2400×1500 | Açık tema |
| `vinty-optimizer-mockup-hero-en.png` | 2400×1260 | İngilizce tanıtım görseli |

Mockup'lardaki ekranlar uygulamanın gerçek arayüzüdür; bilgisayar adı ("DEMO-PC") ve değerler örnek veridir.

## Animasyonlar (`animations/`)

| Dosya | Kullanım |
|---|---|
| `vinty-optimizer-logo-dark.gif` · `-light.gif` | Logo açılış animasyonu (960×360) |
| `vinty-optimizer-tour.gif` | Ürün turu: altı ekran (960×700) |

## Renk ve belirteçler

- [`palette.json`](palette.json): renkler ve kullanım yerleri
- [`tokens.css`](tokens.css): CSS değişkenleri

## Yeniden üretme

SVG logo ve simgeler `node scripts/brand.mjs` ile `src/lib/brand.js` dosyasından üretilir. Uygulama simgeleri bu SVG'lerden PNG/ICO olarak dışa aktarılır (`src-tauri/icons/`).
