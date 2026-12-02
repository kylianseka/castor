<p align="center">
  <img src="frontend/assets/castor.svg" alt="Logo de Castor" width="112" />
</p>

<h1 align="center">Castor</h1>

<p align="center">
  Gestion de tâches local-first qui ouvre ton espace de travail en 1 clic.<br />
  Windows · Tauri 2 + Leptos · 100 % Rust
</p>

<p align="center">
  <a href="https://github.com/kylianseka/castor/releases/latest"><strong>Télécharger pour Windows</strong></a>
  ·
  <a href="CHANGELOG.md">Nouveautés</a>
  ·
  <a href="https://github.com/kylianseka/castor/actions/workflows/ci.yml"><img src="https://github.com/kylianseka/castor/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
</p>

## Pourquoi Castor

Les gestionnaires de tâches gèrent du texte ; ton travail, lui, est dans des dossiers.
Castor relie chaque tâche à ses dossiers et fichiers locaux et les ouvre en un clic,
sans abonnement ni serveur : tout reste sur ton ordinateur, dans une base SQLite.

## Fonctionnalités

- **Contextes** : École, Salarié, Perso… pour séparer tes domaines d'activité.
- **Aujourd'hui** et **Grenouille du jour** : la tâche la plus importante, épinglée en haut.
- **Capture rapide** (Ctrl+Maj+Espace) depuis n'importe quelle application :
  `Rendre TP Spark vendredi à 14h #ecole !haute` est compris tel quel.
- **Espaces de travail** : dossiers et fichiers liés à une tâche, ouverts d'un clic
  (Explorateur ou VS Code), liens cassés signalés.
- **Palette de commandes** (Ctrl+K) pour tout piloter au clavier.
- **Mode focus** : Pomodoro, barre flottante toujours visible, écran Focus plein.
- **Rappels d'échéance** par notification Windows.
- **Paramètres** : contextes, thème clair, sombre ou système, raccourcis, durées Pomodoro.

## Installation

1. Ouvre la [dernière version](https://github.com/kylianseka/castor/releases/latest)
   et télécharge `Castor_<version>_x64-setup.exe`.
2. Lance l'installeur.
3. Si Windows SmartScreen affiche « Windows a protégé votre ordinateur », clique sur
   « Informations complémentaires » puis « Exécuter quand même » : l'installeur n'est pas
   encore signé numériquement.

Configuration requise : Windows 10 ou 11 (WebView2, déjà présent sur ces systèmes).

## Développement

Prérequis : [Rust](https://rustup.rs) stable avec la cible `wasm32-unknown-unknown`,
les Build Tools C++ de Visual Studio, [Trunk](https://trunkrs.dev) et la CLI Tauri 2.

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli --locked
cargo tauri dev
```

Vérifications exécutées par la CI à chaque push :

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Organisation du code :

| Dossier | Rôle |
|---|---|
| `shared/` | Types communs au backend et au frontend (contrat IPC) |
| `capture/` | Parseur de saisie rapide en langage naturel |
| `src-tauri/` | Backend Tauri : SQLite, commandes, raccourcis, minuteur, rappels |
| `frontend/` | Interface Leptos compilée en WebAssembly, composants inspirés de shadcn/ui |

Publier une version : voir [RELEASING.md](RELEASING.md).

## Licence

[MIT](LICENSE) © Kylian Seka
