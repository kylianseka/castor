-- Schéma initial (rapport de cadrage v2, section 7.4).
-- Booléens en INTEGER 0/1, dates en TEXT ISO 8601.

CREATE TABLE contexts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    color_hex TEXT NOT NULL CHECK (color_hex GLOB '#[0-9A-Fa-f][0-9A-Fa-f][0-9A-Fa-f][0-9A-Fa-f][0-9A-Fa-f][0-9A-Fa-f]'),
    icon_name TEXT
);

CREATE TABLE projects (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    context_id INTEGER NOT NULL REFERENCES contexts (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'completed', 'archived')),
    due_date TEXT
);

CREATE TABLE tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id INTEGER REFERENCES projects (id) ON DELETE CASCADE,
    context_id INTEGER NOT NULL REFERENCES contexts (id) ON DELETE CASCADE,
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    priority INTEGER NOT NULL DEFAULT 1 CHECK (priority BETWEEN 1 AND 3),
    is_frog INTEGER NOT NULL DEFAULT 0 CHECK (is_frog IN (0, 1)),
    is_completed INTEGER NOT NULL DEFAULT 0 CHECK (is_completed IN (0, 1)),
    due_date TEXT,
    estimated_minutes INTEGER CHECK (estimated_minutes IS NULL OR estimated_minutes > 0),
    created_at TEXT NOT NULL
);

CREATE TABLE local_resources (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id INTEGER NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    resource_type TEXT NOT NULL CHECK (resource_type IN ('folder', 'file', 'url')),
    path_or_url TEXT NOT NULL,
    label TEXT
);

CREATE TABLE pomodoro_sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id INTEGER NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    duration_minutes INTEGER NOT NULL DEFAULT 25 CHECK (duration_minutes > 0),
    completed_at TEXT NOT NULL
);

CREATE INDEX idx_projects_context ON projects (context_id);
CREATE INDEX idx_tasks_context ON tasks (context_id, is_completed);
CREATE INDEX idx_tasks_project ON tasks (project_id);
CREATE INDEX idx_local_resources_task ON local_resources (task_id);
CREATE INDEX idx_pomodoro_sessions_task ON pomodoro_sessions (task_id);

-- Contextes par défaut. Inbox (id 1) sert de repli pour la capture rapide.
INSERT INTO contexts (name, color_hex, icon_name) VALUES
    ('Inbox', '#737373', 'inbox'),
    ('École', '#2563EB', 'graduation-cap'),
    ('Salarié', '#16A34A', 'briefcase'),
    ('Startup', '#9333EA', 'rocket'),
    ('Perso', '#EA580C', 'house'),
    ('Content', '#DB2777', 'clapperboard');
