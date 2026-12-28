# Eski launcher özellik envanteri

Kaynak olarak masaüstündeki `-tuketici-launcher-main (1)/-tuketici-launcher-main` içindeki README, CMake, `src/main.cpp`, `src/launcher_engine.*` ve ZIP kodu incelendi.

| Eski özellik | Rust sürümündeki durum |
| --- | --- |
| Mojang sürüm manifesti, vanilla kurulum | Var |
| Fabric, Quilt, Forge, NeoForge | Var |
| Kütüphane, asset, native çıkarma ve başlatma | Var |
| Java sürümü tespiti, Temurin HTTPS ve SHA-256 | Var, Windows |
| Birden fazla çevrimdışı ve Microsoft hesap | Var |
| Microsoft cihaz kodu, Xbox/XSTS/Minecraft ve yenileme | Var |
| Windows DPAPI ile token saklama | Var |
| Profil oluşturma, kopyalama, ad değiştirme, silme | Var, kaldırma yalnızca listeden |
| Profil ZIP içe/dışa aktarma | Var, yeni ZIP biçimi ve eski profili bağlama |
| Modrinth / CurseForge arama ve indirme | Var |
| Kart görselleri ve proje galerisi | Eksik |
| Modrinth / CurseForge modpack kurulumu | Var, oyun içinde doğrulama gerekli |
| Mod, resource pack, shader, data pack, dünya indirme | Mod, resource pack ve shader indirme var. Dünya ve hedefli data pack eksik |
| Kurulu mod açma, kapama, silme ve yerel ekleme | Var |
| Skin indirme ve PNG seçme | Var |
| Yerel skin önizlemesi | Eksik |
| Microsoft skin yükleme | Var |
| Sunucu durum sorgusu | Var |
| Ekran görüntüsü galerisi | Var, dosya seçerek önizleme |
| Launcher ve oyun logları | Oyun logu var, kalıcı launcher logu eksik |
| RAM, Java, GC, JVM argümanları, çözünürlük | Var |
| Yüksek işlem önceliği ve GPU tercihi | Var, Windows |
| Horizon Nightly arşivi ve SHA-256 | Var |
| Horizon 26.3 kaynak/ses hazırlığı ve başlatma | Var, oyun içinde doğrulama gerekli |
| Horizon mod kataloğu, .hmod / .hnmod doğrulama ve kurulum | Var, Minecraft 26.3 |
| Minisign yayıncı doğrulaması ve iptal listesi | Var |
| SDK .hmod ve eski .hnmod için yerel istemci derlemesi | Var, iki biçim ayrı derlenir |
| Tema ve özel arka plan | RED/BLU logo ve renk seçimi, üç videodan sahne döngüsü ve ses kontrolü var |
| Windows simgesi ve Inno Setup kurucusu | Eksik |

Notlar özelliklerin kodda bulunmasını belirtir. Canlı servis, hesap girişi ve gerçek oyun oturumu ayrıca doğrulanmalıdır.
