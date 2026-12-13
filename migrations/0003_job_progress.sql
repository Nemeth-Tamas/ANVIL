ALTER TABLE jobs ADD COLUMN progress INTEGER NOT NULL DEFAULT 0 CHECK (progress BETWEEN 0 AND 100);
ALTER TABLE jobs ADD COLUMN message TEXT NOT NULL DEFAULT 'Queued' CHECK (length(message) <= 120);
UPDATE jobs SET progress = 100, message = 'Completed' WHERE state = 'succeeded';
UPDATE jobs SET message = 'Awaiting recovery' WHERE state = 'running';
