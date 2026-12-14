# Marka kimliği

**Vinty** bir ürün ailesinin adıdır. **Vinty Optimizer** bu ailenin ilk ürünüdür ve logo olarak **Vinty | Optimizer** biçiminde yazılır. Marka 0.3.0 sürümünde **Ivily**'nin (geometrik kedi işareti) yerini aldı.

## İşaret: Odak

İki kollu bir **V** ve ondan kopan bir **sinyal noktası**. Uzun sol kol ölçümü, kısa sağ kol yükselişi, nokta ise binlerce ölçümden çıkan tek net içgörüyü temsil eder: uygulamanın "önce ölç, sonra açıkla" ilkesi.

- Kollar tek renktir (koyu zeminde beyaz, açık zeminde mürekkep siyahı).
- Nokta her zaman **Insight Amber**'dır. Tek renk kullanım gereken yerlerde (baskı, damga) nokta da işaretle aynı renge döner.
- Çizgiler yuvarlak uçlu ve yuvarlak birleşimlidir. Küçük boyutlarda (32 px ve altı) çizgi kalınlaşır ve nokta büyür (optik düzeltme).

## Logo düzenleri

| Düzen | Kullanım |
|---|---|
| İşaret | Uygulama simgesi, favicon, profil resmi, alanı dar yerler |
| **Vinty** logosu (işaret + "Vinty") | Marka ailesinin tamamından söz edilen yerler |
| **Vinty \| Optimizer** | Bu ürünün her yerde varsayılan logosu: README, yükleyici, kenar çubuğu, açılış ekranı |

"Vinty" Inter Bold (700) ile, −0,035 em harf aralığıyla yazılır; "Optimizer" Inter Medium (500) ile, ikincil renkte ve ince bir dikey ayraçtan sonra gelir. Logodaki yazılar **vektöre çevrilmiştir**; logo kullanırken yazı tipini yeniden yazmayın, hazır dosyaları kullanın.

Metin içinde ürün adı **Vinty Optimizer** olarak yazılır (ayraç yalnızca logoda kullanılır).

## Renkler

| Ad | Değer | Kullanım |
|---|---|---|
| Ink | `#0B0B0D` | Koyu zemin; açık zeminde işaret ve metin |
| Graphite | `#141417` | Koyu yüzeyler |
| Line | `#2A2A30` | Koyu zeminde kenarlar |
| Zinc 400 | `#A1A1AA` | Koyu zeminde ikincil metin ve "Optimizer" |
| Paper | `#F4F4F5` | Açık zemin |
| **Insight Amber** | `#FFB547` | Sinyal noktası ve vurgu (koyu zemin) |
| Amber, açık zemin | `#E8940F` | Açık zeminde nokta ve grafik vurgu |
| Amber, metin | `#A15F00` | Açık zeminde amber renkli metin (WCAG AA) |

Amber bir **sinyal** rengidir, dolgu rengi değildir: geniş alanlarda, düğmelerde veya arka planlarda kullanmayın. Uygulama arayüzü tek renkli kalır; amber yalnızca işaretin noktasında (`--brand-signal`) görünür, durum bildirmek için kullanılmaz.

## Yazı tipi

- **Inter** (Rasmus Andersson, [SIL Open Font License 1.1](https://openfontlicense.org)): logo yazıları ve tanıtım görselleri.
- **Segoe UI Variable**: uygulama arayüzü (Windows sistem yazı tipi; ek yazı tipi paketlenmez).

## Tek kaynak

Tüm geometri `src/lib/brand.js` dosyasındadır:

- `MARK_STROKE_PATH`, `MARK_STROKE_WIDTH`, `MARK_DOT` (+ küçük boyut değerleri): işaret (64×64 görünüm kutusu)
- `WORDMARK_VINTY`, `WORDMARK_OPTIMIZER`: vektöre çevrilmiş yazılar
- `LOCKUP`: yatay düzenin ölçüleri
- `COLORS`: renkler

Arayüz bileşenleri (`VintyMark.svelte`, `Wordmark.svelte`, `MarkScene.svelte`, `Splash.svelte`) ve dosya varlıkları aynı veriyi kullanır. Geometriyi değiştirdikten sonra:

```powershell
node scripts/brand.mjs
```

Ardından `assets/brand/icons/` altındaki SVG'lerden PNG ve ICO çıktıları ile `src-tauri/icons/` güncellenir.

## Kullanım kuralları

- İşaretin çevresinde en az **noktanın çapı kadar** (işaret yüksekliğinin ~%20'si) boşluk bırakın.
- En küçük kullanım: işaret 16 px; Vinty | Optimizer logosu 20 px yükseklik.
- İşareti döndürmeyin, uzatmayın, eğmeyin; çizgilere gölge veya gradyan eklemeyin (uygulama simgesindeki hafif zemin geçişi hariç).
- Noktanın rengini değiştirmeyin; tek renk kullanım dışında noktayı kollarla aynı renge boyamayın.
- Logoyu düşük kontrastlı veya karışık fotoğraf zeminlerine koymayın.

## Varlıklar

Logolar, simgeler, banner'lar, LinkedIn görselleri, mockup'lar ve animasyonlar: [`assets/brand/`](../assets/brand/README.md).

## Geçiş notları (Ivily → Vinty)

Kullanıcı verisini ve güncelleme zincirini korumak için bazı teknik kimlikler bilerek değiştirilmedi:

| Değişmeyen | Neden |
|---|---|
| Uygulama kimliği `com.efecrtgl.ivilyoptimizer` | Tauri/WebView2 veri konumu ve yükleyici kimliği buna bağlıdır |
| Eski veri klasörü `%LOCALAPPDATA%\IvilyOptimizer` | Varsa kullanılmaya devam eder; karantina kayıtları mutlak yol saklar |
| IEP protokol adı `"iep"` | Kablo biçimi uyumluluğu |
| Güncelleme imza anahtarı | Aynı minisign anahtarı kullanılır |
