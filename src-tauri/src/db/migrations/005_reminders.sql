-- Rappels d'échéance : date du rappel envoyé, pour ne jamais notifier deux fois.

ALTER TABLE tasks ADD COLUMN reminded_at TEXT;
