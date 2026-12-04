# kamae

[English](README.md) | **Türkçe**

> Claude Code için bir güvenlik sıkılaştırma katmanı. Tek komutla secret'ları, hassas dosyaları ve ağ erişimini kilitler — Claude Code'u kullanma şeklini değiştirmeden.

> **Durum:** Pre-alpha, aktif geliştirme aşamasında. Henüz yayınlanmış bir sürüm yok. Şu an neyin çalıştığını aşağıdaki İlerleme bölümünde görebilirsin.

`kamae` (構え), Japon dövüş sanatlarında hazır duruştur: bir şey olmadan önce sakin, dengeli ve korunaklı olmak. Bu projenin fikri de bu.

---

## Demo

![kamae demosu: secret içeren bir prompt ve bir shell komutu engelleniyor, sıradan bir komut geçiyor](docs/demo/demo-tr.svg)

<sub>`kamae` binary'sinin gerçek çalıştırmalarından kaydedildi; ona Claude Code'un hook'lara gönderdiği JSON'un aynısı veriliyor. Sadece yazma efekti simüle ediliyor. Yeniden oluşturmak için: [`docs/demo/record.sh`](docs/demo/record.sh).</sub>

`kamae` hook'ları kurulu bir Claude Code oturumunda:

```text
> bu anahtarı kullan: AKIAIOSFODNN7EXAMPLE

⏺ UserPromptSubmit operation blocked by hook:
  kamae bu prompt'u engelledi: içinde bir secret var gibi görünüyor.
    - aws-access-key-id (AKIA…(20))
  Secret'ı çıkarıp tekrar dene. Secret'ları ortam değişkenlerinde ya da
  bir secret yöneticisinde tut, onlara isimleriyle referans ver.
```

Ajan bir secret'ı shell üzerinden yazmaya çalıştığında, tırnaklarla bölünmüş olsa bile:

```text
$ echo 'AKIA''IOSFODNN7EXAMPLE' > test3.py
Not run · permission denied
│ Reason: kamae, içinde secret olan bir shell komutunu engelledi.
│   - aws-access-key-id (AKIA…(20))
```

Tarayıcı tek başına da çalışır:

```text
$ kamae --lang tr scan "postgres://app:Sup3rS3cretPw@db.internal:5432/app"
1 olası secret bulundu:
  - connection-string-password (Sup3…(13))
```

Secret'lar asla tam olarak yazdırılmaz, sadece maskelenmiş bir önizleme gösterilir.

---

## Neden

Claude Code zaten güçlü güvenlik yapı taşlarıyla geliyor: bir shell sandbox'ı, izin kuralları ve hook'lar. Ama bunların çoğu **varsayılan olarak kapalı** ya da yanlış ayarlanması kolay:

- Sandbox varsayılan olarak kapalı.
- Sandbox açık olsa bile okumalar varsayılan olarak kısıtlanmıyor — `~/.ssh` ve `~/.aws/credentials` okunabilir kalıyor.
- Sandbox kuralları ile dosya aracı izin kuralları birbirinden ayrı. Birinde bir yolu engellemek, diğerinde engellemiyor.
- Bir API anahtarını yanlışlıkla prompt'a yapıştırmanı engelleyen hiçbir şey yok.

`kamae` bu dağınık ayarları tek, sıkı ve test edilmiş bir profile dönüştürür ve Claude Code'da olmayan korumaları ekler.

`kamae` **mevcut Claude Code kurulumun ve kendi aboneliğinle** çalışır. Claude Code'un yerine geçmez, API anahtarı gerektirmez ve Claude kimlik bilgilerine asla dokunmaz.

---

## Nasıl çalışır

`kamae` iki katmandan oluşur.

### 1. Sert katman — ayar profili

Claude Code'un kendi zorlama mekanizmalarını (izin sistemi ve sandbox) kullanır, `settings.json` dosyana yazılır:

- Sandbox açık; sandbox dışı komut çalıştırma kapalı.
- Hassas yollar (`~/.ssh`, `~/.aws`, `~/.gnupg`, `.env*`, …) hem shell komutları (sandbox) hem dosya araçları (izin kuralları) için **ikisinde birden** engellenir.
- Ağ izin listesi boş başlar. Sadece ihtiyacın olan domain'leri eklersin.

### 2. Akıllı katman — hook'lar + tarayıcı

Hook'lar, Claude Code'un kendisinin yapmadığı kontroller için tek ve hızlı bir Rust binary'sini çağırır:

| Hook | Ne yapar |
|---|---|
| `UserPromptSubmit` | İçinde secret olan prompt'ları engeller (AWS, GitHub, Stripe, `sk-…` anahtarları, private key'ler, JWT'ler, yüksek entropili dizeler) ve hangi kuralın tetiklendiğini söyler. |
| `PreToolUse` (Write/Edit) | Ajanın dosyalara secret yazmasını engeller. |
| `PreToolUse` (Bash) | İçinde secret olan shell komutlarını engeller (`echo … > dosya`, `curl -H "Authorization: …"`). `'AKIA''…'` gibi tırnaklarla bölünmüş secret'ları da yakalar. `curl … \| sh` gibi riskli kalıplar için uyarılar planlandı; orada asıl koruma sandbox. |
| `PostToolUse` | Ajanın yaptığı her işlemi yerel bir denetim kaydına yazar (JSONL, `0600`). Hiçbir yere gönderilmez. |
| `SessionStart` | Profilin hâlâ aktif olduğunu kontrol eder, sandbox kapatıldıysa uyarır. |

---

## İlerleme

| Parça | Durum |
|---|---|
| Secret tarayıcı (desenler + entropi, maskelenmiş çıktı) | ✅ Çalışıyor, test edildi |
| `UserPromptSubmit` hook'u | ✅ Çalışıyor, test edildi |
| Write / Edit / MultiEdit / NotebookEdit için `PreToolUse` hook'u | ✅ Çalışıyor, test edildi |
| İngilizce / Türkçe mesajlar | ✅ Çalışıyor |
| Bash için `PreToolUse` hook'u: secret içeren komutları engelleme | ✅ Çalışıyor, test edildi |
| Riskli Bash kalıpları için `PreToolUse` uyarıları | ⏳ Planlandı |
| Denetim kaydı (`PostToolUse`) | ⏳ Planlandı |
| `SessionStart` profil kontrolü | ⏳ Planlandı |
| `install` / `doctor` / `log` komutları | ⏳ Planlandı |
| Claude Code plugin paketi | ⏳ Planlandı |

## Dene (geliştirme sürümü)

```bash
cargo build --release
./target/release/kamae scan "anahtarım AKIA..."
./target/release/kamae --lang tr help
```

Hook'ları şimdiden kullanmak için `kamae` binary'sini `PATH`'ine koy ve [`docs/claude-settings.example.json`](docs/claude-settings.example.json) içindeki hook kayıtlarını `~/.claude/settings.json` dosyana ekle. `kamae install` hazır olduğunda bunu senin yerine yapacak.

**Nerede çalışır:** Terminaldeki Claude Code'da ve Claude masaüstü uygulamasının yerel oturumlarında test edildi. Bulut ve SSH oturumları kendi makinendeki ayarları ve binary'yi okumaz; bu yüzden `kamae` o ortama ayrıca kurulmadıkça orada devrede değildir.

Hook'lar **güvenli tarafta başarısız olur (fail closed)**: `kamae` hook girdisini okuyamazsa işlem sessizce izin verilmek yerine engellenir.

## Planlanan komutlar

```bash
kamae install      # sıkılaştırılmış profili yazar ve hook'ları kurar
kamae doctor       # mevcut Claude Code kurulumunu denetler, açıkları raporlar
kamae scan <metin> # secret tarayıcısını elle çalıştırır
kamae log          # yerel denetim kaydını gösterir
```

`kamae doctor` tek başına da işe yarar: mevcut kurulumunun hangi dosyaları ve ağ yollarını ajana açık bıraktığını gösterir.

---

## Tehdit modeli (v1)

### Kapsam içi

- **Prompt üzerinden secret sızıntısı** — prompt'a yapıştırılan ya da yazılan secret'lar.
- Ajanın **koda secret yazması**.
- Ajanın **hassas dosyaları okuması** (kimlik bilgileri, anahtarlar, `.env`).
- Shell komutlarından **istenmeyen ağ çıkışı**.
- **Görünürlük** — ajanın ne yaptığına dair yerel bir kayıt.

### Kapsam dışı (bkz. backlog)

- **Bilinmeyen secret formatları.** Desen ve entropi kontrolleri bazı secret'ları kaçıracaktır. Yakalama oranları test raporunda yayınlanır.
- **Shell komutlarında kodlanmış ya da çalışma anında oluşturulan secret'lar.** base64/hex ile kodlanmış ya da değişkenlerden çalışma anında birleştirilen bir secret, komut metninde görünmez.
- **Sandbox kaçışları.** `kamae`, Claude Code'un sandbox'ına (macOS'ta Seatbelt, Linux'ta bubblewrap) dayanır. Bunlardaki bir açığı v1'de `kamae` önleyemez.
- **Kötü niyetli yerel kullanıcı.** Kendi makinesinde bir kullanıcı ayarları düzenleyip hook'ları kapatabilir. Yerel bir araç bunu engelleyemez.

### Dürüstlük kuralları

- "Secret'lar asla modele ulaşmaz" demiyoruz. Tam olarak test raporunun gösterdiğini iddia ediyoruz.
- Hook'lar best-effort'tur. Kesin garantiler hook'lardan değil, ayar profilinden (izin sistemi + sandbox) gelir.
- `kamae` **hiçbir ağ isteği yapmaz** ve **telemetri içermez**. Bu testlerle doğrulanır.

---

## Dil desteği

`kamae` **İngilizce** ve **Türkçe** konuşur. Tüm mesajlar, uyarılar ve raporlar iki dilde de mevcuttur.

Dil şu sırayla seçilir:

1. `--lang en` / `--lang tr` parametresi
2. `~/.config/kamae/config.toml` içindeki `language = "tr"` ayarı
3. `KAMAE_LANG` ortam değişkeni
4. `LANG` ortam değişkeni
5. Varsayılan olarak İngilizce

Başka diller için katkılar memnuniyetle karşılanır.

---

## Backlog

v1'den sonra planlanan işler, kabaca öncelik sırasıyla.

### v2 — Daha iyi tespit
- [ ] **Honeytoken'lar (tuzak secret'lar):** yaygın konumlara (`~/.aws/credentials`, …) gerçekçi görünen sahte kimlik bilgileri yerleştirmek. Bunlardan biri bir prompt'ta, araç çıktısında ya da ağ trafiğinde görünürse, formatı ne olursa olsun bu kesinleşmiş bir sızıntıdır.
- [ ] **Bağlam tabanlı secret tespiti:** `token`, `secret`, `password`, `api_key` gibi isimlere atanmış yüksek entropili değerleri, formatları bilinmese bile işaretlemek.
- [ ] **Bilinen güvenli kalıp listesi:** yanlış alarmları azaltmak için UUID'leri, git hash'lerini ve checksum'ları atlamak.
- [ ] Atlatma test korpusuyla (`.e""nv`, base64 ile kodlanmış anahtarlar, bölünmüş dizeler, …) yayınlanan bir yakalama oranı raporu.

### v3 — İzolasyon modu
- [ ] Claude Code'un kendisini daha güçlü bir sınırın içinde çalıştırmak: Linux'ta rootless Podman konteyneri ya da ayrı bir kullanıcı hesabı, macOS'ta hafif bir VM (ör. Lima).
- [ ] Linux'ta isteğe bağlı microVM modu (ör. Firecracker).
- [ ] Sandbox kaçışı tespiti: sandbox'ın engellemesi gereken bir honeytoken okunduğunda alarm vermek.
- [ ] Hedef: "kaçış imkânsız" değil, "sandbox delinirse hasar sınırlı kalır ve fark ederiz".

### v4 — Ekip / şirket modu
- [ ] Profili Claude Code **yönetilen ayarları (managed policy)** olarak dağıtmak, böylece kullanıcılar geçersiz kılamaz (`allowManagedHooksOnly`).
- [ ] Denetim kaydını merkezi bir sisteme (ör. SIEM) aktarmak.
- [ ] Değiştirilemez denetim kaydı: kayıtları hash zinciriyle birbirine bağlamak, böylece silinen ya da değiştirilen kayıtlar fark edilir.

### Kötü niyetli içerik (prompt injection)
- [ ] Klonlanan repolarda, okunan web sayfalarında ve bağımlılıklarda şüpheli talimatları tespit etmek.
- [ ] Veri sızdırma girişimlerini yakalamak için boş ağ izin listesi ve honeytoken'larla birlikte kullanmak.

### Diğer fikirler
- [ ] Mesajlar ve raporlar için daha fazla dil.
- [ ] Belirli teknoloji yığınları için kural paketleri (bulut sağlayıcıları, ödeme sağlayıcıları, CI sistemleri).
- [ ] CI kontrolleri için `kamae doctor --json`.

---

## Güvenlik

`kamae`'yi atlatmanın bir yolunu ya da bir secret'ı açığa çıkarabilecek bir hata mı buldun? Lütfen gizli olarak bildir — bkz. [SECURITY.md](SECURITY.md).

## Sorumluluk reddi

`kamae` bağımsız bir projedir. Anthropic ile bağlantılı değildir ve Anthropic tarafından desteklenmemektedir.

## Lisans

[GPL-3.0](LICENSE)
