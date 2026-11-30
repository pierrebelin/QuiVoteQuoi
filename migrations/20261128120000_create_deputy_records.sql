-- Mandats, fonctions et professions des deputes, conserves avec le referentiel des acteurs.
-- Source: jeu historique officiel AN (AMO30). Voir todo/referentiel-deputes/DEPUTES-PLAN-F2.md.
-- Les lignes sont l'instantane publie: remplacees a chaque ecriture du referentiel.

-- source_uid = identifiant du mandat a la source (PM...), cle naturelle stable.
-- substitute_uid et resumed_mandate_uid restent de simples identifiants: un suppleant sans fiche subsiste.
CREATE TABLE deputy_mandates (
    source_uid TEXT PRIMARY KEY,
    actor_uid TEXT NOT NULL REFERENCES actors(uid) ON DELETE CASCADE,
    legislature SMALLINT NOT NULL,
    department_code TEXT,
    department_name TEXT,
    constituency_number TEXT,
    took_office DATE,
    ended DATE,
    entry_cause TEXT,
    end_cause TEXT,
    resumed_mandate_uid TEXT,
    substitute_uid TEXT,
    substitute_start DATE,
    substitute_end DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE deputy_functions (
    source_uid TEXT PRIMARY KEY,
    actor_uid TEXT NOT NULL REFERENCES actors(uid) ON DELETE CASCADE,
    body_uid TEXT NOT NULL,
    body_kind TEXT NOT NULL,
    body_label TEXT NOT NULL,
    quality TEXT NOT NULL,
    label TEXT NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT deputy_functions_period_ordered CHECK (end_date IS NULL OR end_date >= start_date)
);

CREATE TABLE deputy_professions (
    actor_uid TEXT PRIMARY KEY REFERENCES actors(uid) ON DELETE CASCADE,
    label TEXT NOT NULL,
    socio_category TEXT,
    socio_family TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_deputy_mandates_actor ON deputy_mandates(actor_uid);
CREATE INDEX idx_deputy_mandates_legislature ON deputy_mandates(legislature);
CREATE INDEX idx_deputy_functions_actor ON deputy_functions(actor_uid);
