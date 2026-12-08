# Roadmap (à valider avant implémentation)

## Jalon 0 — Socle

- Monorepo, Tauri 2 + React/Vite/TS, Tailwind + shadcn/ui
- Interface `FeedRepository` + `TauriAdapter` vide
- CI GitHub Actions (build Windows/macOS/Linux)

## Jalon 1 — MVP lecture

- Ajouter/supprimer un flux, import/export OPML
- Fetch + parsing (RSS/Atom/JSON Feed), stockage SQLite
- Liste d'articles, lu/non lu, favoris

## Jalon 2 — Confort

- Mode lecture (Readability), dossiers
- Recherche plein texte (FTS5), raccourcis clavier
- Rafraîchissement en arrière-plan (requêtes conditionnelles)

## Jalon 3 — Distribution

- Auto-update (tauri-updater), signatures, releases GitHub
- Synchro optionnelle via fichier (WebDAV/Dropbox/iCloud) ou API Fever/Miniflux

## Plus tard (si besoin validé)

- Version web (`HttpAdapter` + petit backend), mobile via Tauri 2
