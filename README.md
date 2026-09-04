<div align="center">

# Auth API

### Rust, Actix-Web, PostgreSQL, SQLx ile JWT Auth Sistemi

[![Rust](https://img.shields.io/badge/Rust-000000?style=flat&logo=rust)](https://rust-lang.org)
[![Actix](https://img.shields.io/badge/Actix_Web-FF6B35?style=flat)](https://actix.rs)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-4169E1?style=flat&logo=postgresql)](https://postgresql.org)
[![SQLx](https://img.shields.io/badge/SQLx-FF6B35?style=flat)](https://github.com/launchbadge/sqlx)

</div>

---

## Ekran Goruntuleri

### Register
![Register](screenshots/register.png)

### Login
![Login](screenshots/login.png)

### Profile
![Profile](screenshots/me.png)

---

## Ozellikler

- Kullanici kaydi ve giris (bcrypt sifreleme)
- JWT tabanli yetkilendirme
- Korunan route'larda Auth middleware
- SQLx compile-time sorgu dogrulamasi
- Podman ile PostgreSQL container

## Tech Stack

| Teknoloji | Surum | Amac |
|-----------|-------|------|
| Rust | 1.98 | Programlama dili |
| Actix Web | 4.x | Web framework |
| SQLx | 0.8 | Async PostgreSQL driver |
| PostgreSQL | 16 | Veritabani |
| bcrypt | 0.17 | Sifre hashleme |
| jsonwebtoken | 9.x | JWT olusturma / dogrulama |

## Hizli Baslangic

### 1. PostgreSQL Container

```bash
podman run -d --name auth-postgres \
  -e POSTGRES_USER=authuser \
  -e POSTGRES_PASSWORD=authpass \
  -e POSTGRES_DB=auth_db \
  -p 5432:5432 postgres:16-alpine
```

### 2. Environment Variables

```bash
cp .env.example .env
# .env dosyasini duzenle
```

### 3. Calistir

```bash
cargo run
```

Sunucu `http://127.0.0.1:8080` adresinde baslar.

## API Endpoints

| Method | Endpoint | Auth | Aciklama |
|--------|----------|------|----------|
| `POST` | `/api/auth/register` | - | Yeni kullanici kaydi |
| `POST` | `/api/auth/login` | - | Giris yap, JWT al |
| `GET`  | `/api/auth/me` | Bearer | Mevcut kullanici bilgisi |

## Ornek Kullanim

### Register

```bash
curl -X POST http://localhost:8080/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"user@example.com","username":"johndoe","password":"securepass123"}'
```

### Login

```bash
curl -X POST http://localhost:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"user@example.com","password":"securepass123"}'
```

### Get Profile

```bash
curl http://localhost:8080/api/auth/me \
  -H "Authorization: Bearer <TOKEN>"
```

## Proje Yapisi

```
auth-api/
├── Cargo.toml
├── .env
├── migrations/
│   └── 001_create_users.sql
└── src/
    ├── main.rs          # Sunucu, router
    ├── config.rs         # Environment config
    ├── models.rs         # Modeller
    ├── handlers.rs       # Endpoint handler'lari
    ├── middleware.rs      # JWT Auth middleware
    └── errors.rs         # Hata yonetimi
```

## Lisans

MIT
