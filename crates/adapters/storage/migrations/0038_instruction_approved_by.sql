-- Schema version 38: who approved an instruction (ADR 0153, follow-up of #1164).
-- `approved_by` is the name of the person who approved the text that agents are handed: it is set by
-- the server only, from the proof of the UI (a person writes, or approves a proposal). It is NULL for
-- a text that no person approved (an agent text under `direct`) and for every document stored before
-- this column existed: NULL means "not known", never "a person approved it". There is no way back:
-- an older build that meets this file stops with `SchemaTooNew`.

ALTER TABLE instruction ADD COLUMN approved_by TEXT;
