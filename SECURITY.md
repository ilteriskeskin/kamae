# Security Policy

**English** | [Türkçe](#güvenlik-politikası)

`kamae` is a security tool, so reports about it are taken seriously.

## Reporting a vulnerability

**Please do not open a public issue for security problems.**

Report privately through GitHub:
**[Report a vulnerability](https://github.com/ilteriskeskin/kamae/security/advisories/new)**

Please include:

- What you found and why it matters
- Steps to reproduce (a hook input JSON, a command, or a prompt)
- The `kamae` version (`kamae version`), your OS, and your Claude Code version

**Never include a real secret in a report.** Use fake values, such as AWS's documented example key `AKIAIOSFODNN7EXAMPLE`.

## What to expect

`kamae` is maintained by one person, so timelines are best effort:

- I aim to acknowledge a report within **7 days**.
- I will keep you updated while working on a fix.
- Once fixed, you will be credited in the release notes, unless you prefer not to be.

## Supported versions

`kamae` is pre-alpha. Only the latest commit on `main` receives fixes.

## In scope

- A secret in a **documented format** that `kamae` fails to detect
- A way to make a hook **fail open** (allow an action) when it should block
- `kamae` **printing a secret in full** anywhere (terminal, hook output, logs)
- `kamae` making **any network request**
- Crashes or hangs caused by crafted hook input

## Out of scope

Limitations already listed in the README's threat model, for example:

- Secret formats that are not in the rule set
- Encoded or runtime-computed secrets in shell commands (base64, hex, variables)
- Sandbox escapes in Claude Code's own sandbox
- A local user disabling `kamae` on their own machine

Ideas for improving these are very welcome as normal issues.

---

# Güvenlik Politikası

[English](#security-policy) | **Türkçe**

`kamae` bir güvenlik aracı, bu yüzden ona dair bildirimler ciddiye alınır.

## Açık bildirme

**Lütfen güvenlik sorunları için herkese açık bir issue açma.**

GitHub üzerinden gizli olarak bildir:
**[Açık bildir](https://github.com/ilteriskeskin/kamae/security/advisories/new)**

Lütfen şunları ekle:

- Ne bulduğun ve neden önemli olduğu
- Yeniden üretme adımları (bir hook girdisi JSON'u, bir komut ya da bir prompt)
- `kamae` sürümü (`kamae version`), işletim sistemin ve Claude Code sürümün

**Bildirime asla gerçek bir secret koyma.** AWS'nin dokümantasyondaki örnek anahtarı `AKIAIOSFODNN7EXAMPLE` gibi sahte değerler kullan.

## Ne beklemelisin

`kamae` tek kişi tarafından geliştiriliyor, bu yüzden süreler en iyi çaba esaslıdır:

- Bildirime **7 gün** içinde dönüş yapmayı hedefliyorum.
- Düzeltme üzerinde çalışırken seni bilgilendiririm.
- Düzeltildiğinde, istemediğin sürece sürüm notlarında adın anılır.

## Desteklenen sürümler

`kamae` pre-alpha aşamasında. Sadece `main` dalındaki son commit düzeltme alır.

## Kapsam içi

- **Belgelenmiş bir formattaki** bir secret'ın yakalanmaması
- Bir hook'un engellemesi gerekirken **izin vermesine (fail open)** yol açan bir yöntem
- `kamae`'nin bir secret'ı herhangi bir yerde **tam olarak yazdırması** (terminal, hook çıktısı, kayıtlar)
- `kamae`'nin **herhangi bir ağ isteği** yapması
- Özel hazırlanmış hook girdisinin yol açtığı çökme ya da donmalar

## Kapsam dışı

README'deki tehdit modelinde zaten listelenmiş sınırlamalar, örneğin:

- Kural setinde olmayan secret formatları
- Shell komutlarında kodlanmış ya da çalışma anında oluşturulan secret'lar (base64, hex, değişkenler)
- Claude Code'un kendi sandbox'ındaki kaçışlar
- Yerel bir kullanıcının kendi makinesinde `kamae`'yi devre dışı bırakması

Bunları iyileştirmeye yönelik fikirler normal issue olarak memnuniyetle karşılanır.
