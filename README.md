# Sıkıştır

Windows için çevrimdışı video ve fotoğraf dönüştürme ve küçültme uygulaması. Dosyalarınız bilgisayarınızdan çıkmaz. [English](README.en.md)

**İndir:** [son sürüm](https://github.com/umutlab/sikistir/releases/latest). Kurulum dosyası (`setup.exe`) ya da kurulum gerektirmeyen `portable.zip`. Paketler imzasız olduğu için Windows uyarı gösterebilir.

## Ekran görüntüleri

| Açılış ekranı | Dönüştürme sürerken |
|---|---|
| ![Açılış ekranı](docs/screenshots/bos-acik.png) | ![Dönüştürme sürerken](docs/screenshots/donustur-acik.png) |

| Açık tema | Koyu tema |
|---|---|
| ![Açık tema](docs/screenshots/bitti-acik.png) | ![Koyu tema](docs/screenshots/bitti-koyu.png) |

## Neler yapar

- Sürükleyip bırakılan dosyaları sıraya alır, ilerlemeyi ve kazanılan boyutu gösterir.
- **Küçült:** üç kalite ayarı; videoda isteğe bağlı hedef boyut (ör. 25 MB); en uzun kenarı küçültme.
- **Dönüştür:** video → MP4, WebM, MKV; fotoğraf → JPG, PNG, WebP, AVIF.
- Girdi: MP4, MOV, MKV, AVI, WebM, JPG, PNG, WebP, BMP, TIFF.
- Orijinal dosyaya dokunmaz. Küçültmede sonuç daha büyük çıkarsa dosya oluşturmaz.

## Bilinen sınırlar

- HEIC (iPhone) fotoğrafları henüz desteklenmiyor.
- Fotoğrafların çekim tarihi ve konum bilgisi korunmayabilir.
- AVIF ve JPG çıktılarında saydam alanlar beyaz olur.
- Hareketli WebP/PNG ve GIF desteklenmiyor.
- Altyazılar yalnızca MKV'den MKV'ye korunur. Hedef boyut verilince yalnızca ilk ses parçası kalır.
- Eksik ya da bozuk dosyalar işlenmez.
- Ekran kartıyla hızlandırma (MP4/MKV) yalnızca NVIDIA ile denendi; AMD ve Intel henüz denenmedi. Çalışmazsa video işlemciyle tamamlanır.
- HDR videolar (ör. iPhone) 8 bite iner; bazı ekranlarda renkler soluk görünebilir.
- Uygulama zorla kapatılırsa (Görev Yöneticisi, çökme) `.part` uzantılı yarım dosya kalır; silebilirsiniz.
- Kurulum dosyası imzasızdır; Windows ilk açılışta uyarı gösterebilir.

## Kaynaktan derleme

Gerekenler: Windows 10/11, [Rust](https://rustup.rs) (MSVC), Visual Studio C++ Build Tools, Node.js.

```powershell
npm install
```

```powershell
powershell -ExecutionPolicy Bypass -File scripts/fetch-ffmpeg.ps1
```

```powershell
npm run tauri build
```

Kurulum dosyası `target/release/bundle/nsis/` altında oluşur.

Dağıtılacak kurulum dosyasını ve kurulumsuz (taşınabilir) zip'i birlikte üretmek için:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

## Güncellemeler

Uygulama açılışta GitHub'a yeni sürüm olup olmadığını sorar; dosyalarınız ya da bilgisayarınız hakkında bilgi gönderilmez (her web isteğinde olduğu gibi GitHub IP adresinizi görür). Başlıktaki zil düğmesiyle kapatabilirsiniz. Uygulama kendini güncellemez, indirme sayfasını açar.

Yeni sürüm yayınlamak (depo herkese açık olmalı):

1. Sürümü `src-tauri/tauri.conf.json` ve `src-tauri/Cargo.toml` içinde artırın.
2. `scripts/build-release.ps1` ile paketleri üretin.
3. GitHub'da `v0.2.0` biçiminde etiketli bir sürüm açın, paketleri ekleyin ve değişiklikleri not olarak yazın. Kullanıcılar bu notu görür.

## Lisans

GPL-3.0-or-later. Paketlenen bileşenler: [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
