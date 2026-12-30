-- Registre des condamnations definitives (charte §8.4), saisi a la main.
--
-- ADR-016 : ce registre est a exclure de toute sauvegarde, ou a remettre en
-- brouillon apres restauration. Un effacement doit rester effectif.
--
-- Aucune cle etrangere vers actors ni presidential_candidates (ADR-015) :
-- l'existence d'une fiche se lit a chaque requete.
CREATE SEQUENCE conviction_id_seq AS BIGINT;

CREATE TABLE convictions (
    id BIGINT PRIMARY KEY DEFAULT nextval('conviction_id_seq'),
    last_revision INTEGER NOT NULL CHECK (last_revision > 0),
    reminder_on DATE,
    first_published_on DATE,
    verified_on DATE,
    reviewed_by TEXT
);

ALTER SEQUENCE conviction_id_seq OWNED BY convictions.id;

CREATE TABLE conviction_versions (
    conviction_id BIGINT NOT NULL REFERENCES convictions(id) ON DELETE CASCADE,
    status TEXT NOT NULL CHECK (status IN ('draft', 'published')),
    actor_uid TEXT,
    candidate_id TEXT,
    wikidata_id TEXT NOT NULL,
    court TEXT NOT NULL,
    decided_on DATE NOT NULL,
    offences TEXT[] NOT NULL,
    sentence TEXT NOT NULL,
    sources JSONB NOT NULL,
    entered_by TEXT NOT NULL,
    revision INTEGER NOT NULL CHECK (revision > 0),
    PRIMARY KEY (conviction_id, status),
    CONSTRAINT conviction_versions_fiche
        CHECK (actor_uid IS NOT NULL OR candidate_id IS NOT NULL)
);

-- Trace d'une correction ou d'un retrait, sans lien vers l'entree (ADR-016).
CREATE TABLE conviction_traces (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('corrected', 'withdrawn')),
    reason TEXT,
    recorded_on DATE NOT NULL,
    CONSTRAINT conviction_traces_withdrawal_reason
        CHECK (kind <> 'withdrawn' OR reason IS NOT NULL)
);
