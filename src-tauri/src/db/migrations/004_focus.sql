-- Mode focus : ouverture de l'espace de travail au démarrage et position de la barre.

ALTER TABLE app_settings ADD COLUMN focus_opens_workspace INTEGER NOT NULL DEFAULT 1
    CHECK (focus_opens_workspace IN (0, 1));

-- Position de la barre flottante en pixels physiques, NULL = centrée en haut de l'écran.
ALTER TABLE app_settings ADD COLUMN focus_bar_x INTEGER;
ALTER TABLE app_settings ADD COLUMN focus_bar_y INTEGER;
