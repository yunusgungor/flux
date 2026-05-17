# Flux Yayın Kontrol Listesi

## ✅ Tamamlanan İşlemler

- [x] 8 iterasyon (v0.0.4 - v0.5.2)
- [x] 8 Git tag
- [x] MIT LICENSE
- [x] README.md
- [x] Cargo.toml metadata
- [x] Docker image (flux-runner:v0.5.2)
- [x] crates.io paketi (hazır - yayın bekleniyor)
- [x] Local git repo hazır

## ⏳ Bekleyen İşlemler

### 1. GitHub Repo Oluşturma

Tarayıcıda yap:
1. https://github.com/new adresine git
2. Repository name: `flux`
3. Public seç
4. "Create repository" butonuna tıkla

### 2. Local Repo'yu Push Etme

Terminalde:
```bash
cd ~/projelerim/flux

# Remote ekle (eğer ekli değilse)
git remote add origin https://github.com/yunusgungor/flux.git

# Push et
git push -u origin master

# Tüm tag'leri push et
git push origin --tags
```

### 3. GitHub Release Oluşturma

GitHub'da:
1. Repo sayfasına git
2. "Releases" sekmesi → "Create a new release"
3. "Choose a tag" → v0.5.2 seç
4. "Generate release notes" → "Publish release"

### 4. crates.io Yayını (Opsiyonel)

```bash
cargo login
# GitHub'dan aldığın token'i gir

cargo publish
```

### 5. Docker Hub Yayını (Opsiyonel)

```bash
# Docker Hub'a giriş
docker login

# Tag'i güncelle
docker tag flux-runner:v0.5.2 yunusgungor/flux-runner:v0.5.2
docker tag flux-runner:v0.5.2 yunusgungor/flux-runner:latest

# Push et
docker push yunusgungor/flux-runner:v0.5.2
docker push yunusgungor/flux-runner:latest
```

## 🎯 Yayın Sonrası

- [ ] GitHub Actions CI/CD ekle
- [ ] docs.rs doğrulama
- [ ] crates.io doğrulama
- [ ] Docker Hub doğrulama
