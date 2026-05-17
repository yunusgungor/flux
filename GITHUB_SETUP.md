# GitHub'a Yükleme Talimatları

## 1. GitHub'da Repo Oluştur

GitHub'da giriş yap ve yeni repo oluştur:
- Repo adı: `flux`
- Public veya Private (tercihinize göre)
- README, .gitignore, LICENSE **EKLEME** (zaten hazır)

## 2. Local Repo'yu Bağla

```bash
cd ~/projelerim/flux

# Remote ekle
git remote add origin https://github.com/yunusgungor/flux.git

# Push et
git push -u origin master
```

## 3. GitHub Pages (Opsiyonel)

Docs için GitHub Pages aktif edebilirsin:
- Settings → Pages → Source: master branch /docs folder

## 4. crates.io Yayını (Opsiyonel)

```bash
cargo login  # Token gir
cargo publish
```

## Mevcut Durum

- ✅ 8 versiyon (v0.0.4 - v0.5.2)
- ✅ 8 Git tag
- ✅ Docker image hazır
- ✅ crates.io paketi hazır
- ⏳ GitHub push bekleniyor
