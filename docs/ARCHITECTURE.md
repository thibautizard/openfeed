# Architecture (cible)

## Vue d'ensemble

```
React UI (packages/ui)
   │  appelle
   ▼
FeedRepository (interface TypeScript)
   ├── TauriAdapter ──invoke()──▶ Rust (apps/desktop/src-tauri)
   │                                ├── fetch HTTP + feed-rs (RSS/Atom/JSON Feed)
   │                                ├── scheduler tokio (ETag / If-Modified-Since)
   │                                └── SQLite (+ FTS5)
   └── HttpAdapter (optionnel, plus tard) ──▶ API distante
```

## Pourquoi ce découpage

- Le front est du web pur : mêmes composants en desktop et, si besoin, en navigateur.
- Seule la couche d'accès aux données change selon la cible.
- Le fetch côté Rust évite CORS, le piège principal d'un lecteur RSS en web.

## Modèle de données (esquisse)

- `feeds` : id, url, titre, dossier, etag, last_modified, dernier fetch
- `articles` : id, feed_id, guid, titre, url, contenu, date, lu, favori
- `folders` : id, nom
- Table virtuelle FTS5 sur `articles(titre, contenu)`

## Hors périmètre initial

IA/résumés, synchro multi-appareils, comptes, flux premium, scraping de pages sans RSS.
