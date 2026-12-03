-- DB themes (internal themes design record section 6): the theme library.
-- A theme is a set of files (pages, CSS, JS, one settings
-- schema) stored as TEXT rows; whole-theme revisions
-- snapshot the set on every save; the single active
-- pointer lives on the shop settings row, so "which theme
-- is live" has exactly one source of truth.
--
-- A backup was taken and restore-proven before this
-- migration was written.

CREATE TABLE themes (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name TEXT NOT NULL,
    settings_schema TEXT NOT NULL DEFAULT 'null',
    settings_values TEXT NOT NULL DEFAULT '{}',
    published_settings_values TEXT NOT NULL DEFAULT '{}',
    created_by BIGINT NOT NULL,
    updated_by BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE theme_files (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    theme_id BIGINT NOT NULL REFERENCES themes(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('page', 'css', 'js', 'json')),
    body TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    updated_by BIGINT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (theme_id, path)
);

CREATE INDEX theme_files_theme_idx ON theme_files (theme_id, path);

CREATE TABLE theme_revisions (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    theme_id BIGINT NOT NULL REFERENCES themes(id) ON DELETE CASCADE,
    snapshot TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    edited_by BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX theme_revisions_theme_idx ON theme_revisions (theme_id, id DESC);

ALTER TABLE shop_settings
    ADD COLUMN active_theme_id BIGINT REFERENCES themes(id) ON DELETE SET NULL;
