-- Grenouille du jour : une seule tâche à la fois, valable pour la journée de désignation.

ALTER TABLE tasks ADD COLUMN frog_date TEXT;

-- Les éventuelles grenouilles antérieures n'ont pas de date : on les retire.
UPDATE tasks SET is_frog = 0 WHERE is_frog = 1;

-- Garantit au niveau de la base qu'il n'existe jamais deux grenouilles.
CREATE UNIQUE INDEX idx_tasks_single_frog ON tasks (is_frog) WHERE is_frog = 1;

CREATE INDEX idx_tasks_due_date ON tasks (due_date);
