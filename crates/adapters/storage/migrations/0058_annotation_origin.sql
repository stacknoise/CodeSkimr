-- Schema version 58: where the words of an annotation come from (ADR 0257).
--
-- `user` for everything a person wrote, `ai_review` for a task that was made from a finding of the
-- AI code review. It is fixed when the annotation is made; no update changes it. Rows written
-- before this version are `user`.

ALTER TABLE annotation ADD COLUMN origin TEXT NOT NULL DEFAULT 'user';
