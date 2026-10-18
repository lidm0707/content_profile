CREATE TABLE IF NOT EXISTS content_tags (
    id SERIAL PRIMARY KEY,
    content_id INTEGER NOT NULL REFERENCES content(id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (content_id, tag_id)
);

CREATE INDEX IF NOT EXISTS idx_content_tags_content ON content_tags (content_id);
CREATE INDEX IF NOT EXISTS idx_content_tags_tag ON content_tags (tag_id);
