# OpenFeed — lecteur RSS desktop gratuit (alternative à Feedly)

## Statut

Phase de cadrage. **Aucun code n'est implémenté.** Ne rien scaffolder ni installer sans demande explicite de l'utilisateur.

## Contexte

- Développeur web (React/TS), objectif : app desktop gratuite, offline-first, sans backend au départ.
- Langue de travail : français.

## Stack décidée

| Couche           | Choix                                                       |
| ---------------- | ----------------------------------------------------------- |
| Shell desktop    | Tauri 2                                                     |
| Front            | React + TypeScript + Vite                                   |
| UI               | Tailwind + shadcn/ui                                        |
| Données / état   | TanStack Query + Zustand                                    |
| Stockage         | SQLite (tauri-plugin-sql + Drizzle), FTS5 pour la recherche |
| Parsing des flux | Rust `feed-rs` (fetch côté Tauri, pas de CORS)              |
| Mode lecture     | @mozilla/readability                                        |
| Rafraîchissement | tokio + requêtes conditionnelles (ETag / If-Modified-Since) |
| Distribution     | GitHub Actions + tauri-updater                              |

## Règles d'architecture

1. L'UI n'accède jamais directement à Tauri ni à SQLite : elle passe par l'interface `FeedRepository` (`getFeeds`, `refresh`, `markRead`, …).
2. Implémentations : `TauriAdapter` (desktop) maintenant ; `HttpAdapter` (web/sync) seulement si le besoin apparaît.
3. Monorepo prévu : `packages/ui` (composants partagés), `apps/desktop` (Tauri), `apps/web` (plus tard, optionnel).
4. Pas de backend tant qu'aucun besoin réel (synchro, web, push) n'est validé. Synchro future : WebDAV/fichier, ou API Fever/Miniflux.
5. Tester le rendu sur WebKit (macOS/Linux) et pas seulement Chromium (Windows) ; éviter les API CSS/JS trop récentes.

## Conventions

- TypeScript strict, pas de `any`.
- Commits courts, impératifs, en français ou anglais de façon cohérente.
- Voir `docs/ROADMAP.md` pour l'ordre de livraison et `docs/ARCHITECTURE.md` pour le détail.
