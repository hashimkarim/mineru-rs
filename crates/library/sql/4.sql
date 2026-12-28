-- The digest of the plan by which long pages were divided, so that a batch whose files are both lost is known.
ALTER TABLE parses ADD COLUMN pagination_plan_sha256 TEXT;
