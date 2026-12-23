-- Lien source d'une candidature a sa fiche de depute de la 17e legislature.
-- Les trois donnees du lien vont ensemble ou aucune ; le destinataire du lien
-- doit avoir un mandat de 17e dans le referentiel des mandats (RM-02, RM-03, RM-06).

ALTER TABLE presidential_candidates
    ADD COLUMN deputy_uid TEXT,
    ADD COLUMN deputy_source_url TEXT,
    ADD COLUMN deputy_source_label TEXT,
    ADD CONSTRAINT presidential_candidates_deputy_link_complete CHECK (
        (deputy_uid IS NULL AND deputy_source_url IS NULL AND deputy_source_label IS NULL)
        OR (
            deputy_uid IS NOT NULL
            AND deputy_source_url IS NOT NULL
            AND deputy_source_label IS NOT NULL
            AND length(trim(deputy_uid)) > 0
            AND deputy_source_url LIKE 'https://%'
            AND length(trim(deputy_source_label)) > 0
        )
    );

CREATE FUNCTION check_candidate_deputy_link() RETURNS trigger AS $$
BEGIN
    IF NEW.deputy_uid IS NOT NULL AND NOT EXISTS (
        SELECT 1
          FROM deputy_mandates
         WHERE actor_uid = NEW.deputy_uid
           AND legislature = 17
    ) THEN
        RAISE EXCEPTION 'candidate % links % without a 17th legislature mandate',
            NEW.id, NEW.deputy_uid;
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER presidential_candidates_deputy_link_check
    BEFORE INSERT OR UPDATE ON presidential_candidates
    FOR EACH ROW EXECUTE FUNCTION check_candidate_deputy_link();
