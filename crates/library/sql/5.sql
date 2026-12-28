-- Text that need not be read from the results is set aside, and divided into words again when the server starts.
CREATE TABLE fts_contents_migration_v5 (
    sha256 TEXT PRIMARY KEY NOT NULL,
    tier TEXT,
    text TEXT NOT NULL,
    title TEXT NOT NULL,
    author TEXT NOT NULL
);
-- Only names and numbers are sorted, not the long text.
WITH ranked AS (
    SELECT rowid AS id, ROW_NUMBER() OVER (
        PARTITION BY sha256
        ORDER BY CASE tier
            WHEN 'advanced' THEN 4 WHEN 'standard' THEN 3
            WHEN 'basic' THEN 2 WHEN 'flash' THEN 1 ELSE 0
        END DESC, rowid DESC
    ) AS rn
    FROM fts_contents
    WHERE sha256 IS NOT NULL AND sha256 != ''
      AND sha256 NOT IN (SELECT sha256 FROM fts_rebuild_queue)
)
INSERT INTO fts_contents_migration_v5 (sha256, tier, text, title, author)
SELECT sha256, tier, COALESCE(text, ''), COALESCE(title, ''), COALESCE(author, '')
FROM fts_contents
WHERE rowid IN (SELECT id FROM ranked WHERE rn = 1);

-- Rows that wait since version 3 are kept, hidden by the queue.
CREATE TEMP TABLE _fts_contents_queued_v5 AS
SELECT sha256, tier, text, title, author FROM fts_contents
WHERE sha256 IS NOT NULL AND sha256 != ''
  AND sha256 IN (SELECT sha256 FROM fts_rebuild_queue);
DROP TABLE fts_contents;
CREATE VIRTUAL TABLE fts_contents USING fts5(
    sha256 UNINDEXED,
    tier UNINDEXED,
    text,
    title,
    author,
    tokenize="unicode61 remove_diacritics 2 categories 'L* N* Co Mn Mc'"
);
INSERT INTO fts_contents (sha256, tier, text, title, author)
SELECT sha256, tier, text, title, author FROM _fts_contents_queued_v5;
DROP TABLE _fts_contents_queued_v5;

CREATE TABLE fts_filenames_migration_v5 (
    file_id INTEGER PRIMARY KEY NOT NULL,
    filename TEXT NOT NULL,
    ext TEXT NOT NULL
);
INSERT INTO fts_filenames_migration_v5 (file_id, filename, ext)
SELECT file_id, COALESCE(filename, ''), COALESCE(ext, '')
FROM (
    SELECT file_id, filename, ext, ROW_NUMBER() OVER (PARTITION BY file_id ORDER BY rowid DESC) AS rn
    FROM fts_filenames WHERE typeof(file_id) = 'integer'
)
WHERE rn = 1;
DROP TABLE fts_filenames;
CREATE VIRTUAL TABLE fts_filenames USING fts5(
    file_id UNINDEXED,
    filename,
    ext,
    tokenize="unicode61 remove_diacritics 2 categories 'L* N* Co Mn Mc'"
);
