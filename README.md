# Tüketici Launcher · Rust

Minecraft Java Edition için Rust ve egui ile yazılmış masaüstü launcher. Arayüz Türkçedir. Windows x64 hedeflenmiştir. Minecraft, Microsoft ve Horizon ile resmî bir bağlantısı yoktur.

## Çalıştırma

Rust stable ve Windows için Visual Studio C++ Build Tools (MSVC ve Windows SDK) gerekir.

```powershell
cargo run --release --locked
```

Derlenmiş uygulama `target/release/tuketici-launcher.exe` konumuna yazılır. Minecraft, Java ve mod indirmeleri ağ bağlantısı gerektirir. Microsoft girişi için cihaz kodu kullanılır. Hesap oturumları Windows DPAPI ile mevcut kullanıcıya bağlı biçimde saklanır.

## GitHub üzerinden Windows kurulumu

Depoya bu klasörün **içeriğini** yükleyin. `.github/workflows/windows-setup.yml` dosyasını ve `assets` klasörünü de ekleyin. GitHub Actions etkinse her gönderimde testler çalışır ve Windows x64 kurulum dosyası hazırlanır.

1. GitHub’da **Actions → Windows Setup** bölümünü açın.
2. Gerekirse **Run workflow** ile derlemeyi başlatın.
3. Başarılı çalışmanın **Artifacts** bölümünden `TuketiciLauncher-Windows-Setup` paketini indirin.
4. Paketin içindeki `TuketiciLauncher-<sürüm>-win64-Setup.exe` dosyası kurulum programıdır.

Kurulum sürümü `Cargo.toml` içindeki `package.version` alanından alınır. Windows Server çalıştırıcılarında Media Foundation bulunmayabileceği için GitHub testleri video bütünleşme testlerini atlar. Normal uygulama derlemesi video özelliğini içerir. Video testleri Media Foundation bulunan Windows bilgisayarda `cargo test --locked` ile çalıştırılabilir.

Video dosyası 25 MiB sınırını geçtiği için kaynakları Git veya GitHub Desktop ile gönderin. GitHub’ın tarayıcı yüklemesi bu dosyayı kabul etmez. `target`, `bin` ve `dist` klasörleri Git tarafından yok sayılır.

Yerelde kurulum üretmek için Rust, MSVC ve Inno Setup 6 kurulu olmalıdır. Ardından:

```powershell
rustup target add x86_64-pc-windows-msvc
./tools/build_windows_installer.ps1
```

Kurulum dosyası `dist` klasörüne yazılır. Gömülü logo, video ve ses için dağıtım haklarını kontrol edin. Projenin MIT lisansı üçüncü taraf medya dosyalarına hak vermez.

## Kullanım

İlk açılışta RED veya BLU logosunu seçin. Seçim renkleri ve logoyu tüm launcher’da değiştirir. Sol üstteki logo veya başlıktaki takım düğmesiyle seçimi tekrar açabilirsiniz.

Ana sayfada verilen üç videodan seçilen sahneler döngü halinde oynar. Gömülü video 1600×900, 30 kare/s ve özgün zamanlamadadır. Görüntü, tamamı görünecek biçimde oranı korunarak yerleştirilir. Oynatma ayrı bir iş parçacığında Windows Media Foundation ile yapılır. Ekrana gönderilen kare boyutu görüntü alanına göre ayarlanır. Kaynak videolardan biri 426×240 olduğu için o sahnelerin ayrıntı düzeyi sınırlıdır. Ses başlangıçta kapalıdır. Ana ekrandaki **Ses kapalı** düğmesiyle açılabilir. **Ayarlar → Görünüm** bölümünde hareketli arka plan kapatılabilir. Başka sayfaya geçince oynatma durur.

RED için sıcak kırmızılar ve krem tonları, BLU için mat mavi ve sarı vurgular kullanıldı. Renk yaklaşımı [Valve’ın TF2 görsel tasarım çalışmasından](https://cdn.akamai.steamstatic.com/apps/valve/2007/NPAR07_IllustrativeRenderingInTeamFortress2.pdf) esinlenir. Logolar sağlanan dosyalardır.

Gömülü görüntüyü yeniden hazırlamak için `tools/build_tf2_video.ps1` dosyası FFmpeg ve kaynak videoların bulunduğu klasörü kullanır. Kesim zamanları `assets/tf2-scenes.json` dosyasındadır. Buradaki `frames` değerleri eski 15 kare/s zaman tabanındaki süreyi belirtir.

Profiller sayfasında bir sürüm ve yükleyici seçip profil oluşturun. Ana sayfadan **Sürümü kur / onar** ile dosyaları indirin ve **Oyunu başlat** ile çalıştırın. Java yolu boş bırakılırsa uygun Java bulunur veya Windows için Temurin indirilir. NeoForge sürümünü elle belirtin.

Ana sayfada ve profil oluştururken sürüm listesinden seçim yapılabilir. Skinler sayfasında kullanıcı adıyla indirme, alternatif skin kaynağı ve baş önizlemesi bulunur.

**Horizon → Nightly indir ve 26.3 hazırla** uyumlu resmî Nightly sürümünü seçer, imzasını ve arşiv özetini doğrular, Java 25 JDK ile Minecraft 26.3 dosyalarını ve sesleri hazırlar. **Horizon başlat** eksik hazırlığı da otomatik yapar. En yeni Nightly farklı bir Minecraft sürümünü hedefliyorsa 26.3 ile uyumlu sürüm seçilir.

Horizon sayfasında mod adı veya kimliğiyle anlık arama yapılabilir. Katalog sayfa açılınca yüklenir. Diğer oyun sürümleri isteğe bağlı gösterilir. 26.3 için SDK tabanlı yerel `.hmod` paketleri kurulabilir.

SDK modlarını kurduktan sonra **Yerel modlarla istemci derle** düğmesini kullanın. İlk derleme resmi Horizon aracını, SDK dosyalarını ve sabit Rust araç zincirini otomatik indirir. Birkaç GB disk alanı ve birkaç dakika gerekebilir. Modların kaynak kodu ve bağımlılıkları kullanıcı izinleriyle çalışır. Yalnızca güvendiğiniz modları derleyin. Modlar değişirse istemciyi yeniden derleyin. Eski `.hnmod` ve SDK `.hmod` modları aynı derlemede karıştırılamaz.

Windows’ta Horizon ve yardımcı süreçler ayrı konsol penceresi açmadan başlatılır.

Windows testinde Horizon kurulumu ve kaynak hazırlığı tamamlandı. İstemciyi bir karelik başlatma testinde kaynaklar yüklendi, ardından süreç `-1073741816` koduyla kapandı. Oyun görüntüsü doğrulanamadı. Başlatma çıktısı Horizon sayfasındaki **Horizon günlüklerini aç** üzerinden incelenebilir.

CurseForge için anahtarsız proje adı veya adresiyle bilgi araması yapılabilir. Dosyayı CurseForge sitesinden indirip yerel mod olarak ekleyebilirsiniz. Genel arama da sitede açılır. Uygulama içinden doğrudan arama ve indirme için CurseForge geliştirici API anahtarı gerekir. Anahtarsız proje bilgisi CFWidget üzerinden alınır.

Eski launcher verileri `%APPDATA%/SoldierGamingMinecraft` altında kalır. Rust ayarları `rust-launcher.json` dosyasına yazılır. **Eski profilleri bul** mevcut profil klasörlerini bağlar. Varsayılan profil bağlandığında eski `.minecraft` klasörü oyun dizini olarak kullanılır. Eski hesaplar otomatik aktarılmaz. Profil listeden kaldırıldığında oyun dosyaları korunur.

## Özellikler

- Vanilla, Fabric, Quilt, Forge ve NeoForge kurulumu
- Sürüm manifesti, kitaplık, varlık ve yerel kitaplık hazırlığı
- Java seçimi ve SHA-256 doğrulamalı Temurin kurulumu
- Çevrimdışı hesaplar ve Microsoft cihaz koduyla giriş, oturum yenileme
- Profil oluşturma, kopyalama, yeniden adlandırma, ZIP dışa/içe aktarma
- Modrinth ve CurseForge araması ve indirme, modpack içe aktarma
- Modları etkinleştirme, devre dışı bırakma, silme ve yerel JAR ekleme
- Skin indirme, yerel PNG seçme, Microsoft hesabına yükleme
- Sunucu durum sorgusu, ekran görüntüsü görüntüleme, oyun logu
- RAM, Java, GC, JVM argümanları, çözünürlük, işlem önceliği ve Windows GPU tercihi
- Horizon Nightly Windows arşivi indirme, SHA-256 doğrulama, 26.3 kaynak ve ses hazırlığı, istemciyi başlatma
- Horizon mod kataloğu, SDK tabanlı yerel mod kurulumu ve resmi araçla derleme
- Mor vurgulu koyu arayüz, simgeli gezinme ve özgün izometrik ana ekran

## Sınırlar

Minecraft mod arama sonuçlarının görsel galerileri henüz yoktur. Veri paketi için hedef dünya seçimi henüz desteklenmez. Modrinth ve CurseForge dosya bağımlılıkları otomatik çözülmez. Forge ve NeoForge kurulumu ilgili yükleyicinin Java kurucusunu çalıştırır. Eski Microsoft oturumları aktarılmaz, yeniden giriş gerekir.

Horizon yerel Rust modları kullanıcı izinleriyle kod çalıştırabilir. İmza doğrulaması ve kaynak derleme zinciri tamamlanmadan bunları güvenli kabul etmeyin.

Eski C++ uygulamasından çıkarılan ayrıntılı özellik listesi için [FEATURES.md](FEATURES.md) dosyasına bakın.
