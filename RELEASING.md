# Publier une version de Castor

La publication est automatisée par [`.github/workflows/release.yml`](.github/workflows/release.yml) :
pousser un tag `vX.Y.Z` construit l'installeur Windows et crée une **Release en brouillon**.
Rien n'est rendu public sans une validation manuelle sur GitHub.

## 1. Préparer la version

1. Partir d'une `main` à jour et verte en CI.
2. Choisir le numéro selon le [versionnage sémantique](https://semver.org/lang/fr/) :
   correctif `0.2.1`, nouvelles fonctionnalités `0.3.0`, rupture `1.0.0`.
3. Mettre à jour la version, **à un seul endroit** : `version` dans la section
   `[workspace.package]` du `Cargo.toml` racine. L'application et l'installeur la reprennent.
4. Dans `CHANGELOG.md`, renommer la section `[Non publié]` en `[X.Y.Z] - AAAA-MM-JJ`
   et rouvrir une section `[Non publié]` vide au-dessus.
5. Commiter (par exemple « Prépare la version 0.2.0 ») et pousser sur `main`.

## 2. Déclencher la construction

```powershell
git tag v0.2.0
git push origin v0.2.0
```

Le workflow vérifie d'abord que le tag correspond à la version du `Cargo.toml` :
un tag `v0.2.0` sur un `Cargo.toml` resté en `0.1.0` échoue immédiatement.

## 3. Publier

1. Suivre la construction dans l'onglet **Actions** du dépôt (une vingtaine de minutes).
2. Ouvrir **Releases**, relire le brouillon `Castor vX.Y.Z` et son installeur
   `Castor_X.Y.Z_x64-setup.exe`.
3. Tester l'installeur sur une machine Windows, puis cliquer sur **Publish release**.

## En cas d'échec

- **Tag erroné** : supprimer le tag local et distant, corriger, recommencer.

  ```powershell
  git tag -d v0.2.0
  git push origin :refs/tags/v0.2.0
  ```

- **Brouillon raté** : le supprimer depuis la page Releases avant de relancer le tag.
