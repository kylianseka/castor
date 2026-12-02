# Journal des versions

Toutes les évolutions notables de Castor sont consignées ici.
Format inspiré de [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/),
versions selon le [versionnage sémantique](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté
- Gestion des tâches par contextes (Inbox, École, Salarié, Startup, Perso, Content), stockées localement dans SQLite.
- Écran « Aujourd'hui » avec la Grenouille du jour, unique et renouvelée chaque jour.
- Capture rapide depuis n'importe quelle application (Ctrl+Maj+Espace) avec saisie en langage naturel : `#contexte`, `!priorité`, dates et heures.
- Dossiers et fichiers liés aux tâches, ouverts en 1 clic, avec signalement et repointage des liens cassés.
- Palette de commandes (Ctrl+K) pour naviguer, lancer un focus ou ouvrir un espace de travail au clavier.
- Mode focus : minuteur Pomodoro, notifications de fin de session, barre flottante toujours visible et écran Focus plein.
- Rappels d'échéance par notification Windows, une seule fois par tâche.
- Paramètres : contextes, thème clair, sombre ou système, raccourci de capture, durées Pomodoro, ouverture des dossiers avec l'Explorateur ou VS Code.
