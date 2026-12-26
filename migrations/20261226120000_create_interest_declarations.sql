-- Declarations d'interets publiees par la HATVP : un instantane, une ligne par
-- personne et par qualite, remplace en entier a chaque ingestion (ADR-013).
--
-- Rien n'est filtre ni compte sur le contenu des rubriques : elles sont
-- conservees en un document, lu pour une personne a la fois.
CREATE TABLE interest_declarations (
    actor_uid TEXT NOT NULL REFERENCES actors(uid) ON DELETE CASCADE,
    capacity TEXT NOT NULL CHECK (capacity IN ('deputy', 'government_member')),
    state TEXT NOT NULL CHECK (state IN ('published', 'nothing_published', 'not_carried')),
    document_name TEXT,
    kind TEXT,
    deposited_on DATE,
    published_on DATE,
    page_path TEXT,
    pending_since DATE,
    read_at TIMESTAMPTZ,
    sections JSONB,
    PRIMARY KEY (actor_uid, capacity)
);

-- La HATVP rejoint les sources suivies au journal d'ingestion.
ALTER TABLE ingestion_checks
    DROP CONSTRAINT ingestion_checks_source,
    ADD CONSTRAINT ingestion_checks_source
        CHECK (source IN ('actor_registry', 'interest_declarations', 'dossiers', 'scrutins', 'amendments'));
