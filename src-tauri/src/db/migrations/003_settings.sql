-- Réglages de l'application : une seule ligne (id = 1), colonnes typées et contraintes.

CREATE TABLE app_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    theme TEXT NOT NULL DEFAULT 'system' CHECK (theme IN ('light', 'dark', 'system')),
    capture_shortcut TEXT NOT NULL DEFAULT 'shift+control+Space',
    pomodoro_work_minutes INTEGER NOT NULL DEFAULT 25 CHECK (pomodoro_work_minutes BETWEEN 1 AND 120),
    pomodoro_break_minutes INTEGER NOT NULL DEFAULT 5 CHECK (pomodoro_break_minutes BETWEEN 1 AND 120),
    folder_opener TEXT NOT NULL DEFAULT 'explorer' CHECK (folder_opener IN ('explorer', 'vscode')),
    vscode_path TEXT
);

INSERT INTO app_settings (id) VALUES (1);
