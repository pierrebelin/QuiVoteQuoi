-- Composition datee des gouvernements de la legislature, conservee avec le
-- referentiel des acteurs. Source: jeu historique officiel AN (AMO30). Issue #1520.
-- Les lignes sont l'instantane publie: remplacees a chaque ecriture du referentiel.
-- Le jeu ne porte aucun decret: ni numero NOR, ni date de publication au JO.

-- Organe GOUVERNEMENT : un gouvernement forme a une date, sous son nom court publie.
CREATE TABLE governments (
    uid TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    start_date DATE NOT NULL,
    end_date DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT governments_period_ordered CHECK (end_date IS NULL OR end_date >= start_date)
);

-- Organe MINISTERE : un poste occupe par un membre (ministere, secretariat d'Etat).
CREATE TABLE government_offices (
    uid TEXT PRIMARY KEY,
    government_uid TEXT NOT NULL REFERENCES governments(uid) ON DELETE CASCADE,
    label TEXT NOT NULL,
    short_label TEXT NOT NULL,
    precedence SMALLINT,
    start_date DATE NOT NULL,
    end_date DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT government_offices_period_ordered CHECK (end_date IS NULL OR end_date >= start_date)
);

-- source_uid = identifiant du mandat a la source (PM...), cle naturelle stable.
-- Un interim ou une nomination en affaires courantes est un mandat distinct:
-- deux lignes peuvent designer la meme personne sur le meme poste.
CREATE TABLE government_memberships (
    source_uid TEXT PRIMARY KEY,
    actor_uid TEXT NOT NULL REFERENCES actors(uid) ON DELETE CASCADE,
    office_uid TEXT NOT NULL REFERENCES government_offices(uid) ON DELETE CASCADE,
    quality TEXT NOT NULL,
    label TEXT NOT NULL,
    precedence SMALLINT,
    start_date DATE NOT NULL,
    end_date DATE,
    publication_date DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT government_memberships_period_ordered CHECK (end_date IS NULL OR end_date >= start_date)
);

CREATE INDEX idx_government_offices_government ON government_offices(government_uid);
CREATE INDEX idx_government_memberships_office ON government_memberships(office_uid);
