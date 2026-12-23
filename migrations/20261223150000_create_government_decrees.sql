-- Decrets du Journal officiel relatifs au Gouvernement (#1520) : nominations,
-- compositions, cessations de fonctions, attributions. Rien n'est saisi a la
-- main : lignes extraites de l'open data JORF de la DILA, archive globale du
-- 2026-11-08 puis archives quotidiennes jusqu'a la derniere inscrite plus bas.
-- La veille quotidienne reprend a l'archive suivante.
--
-- Le rattachement d'un decret a un mandat est calcule a la lecture, jamais
-- stocke : corriger la regle suffit a corriger tous les liens.
CREATE TABLE government_decrees (
    id TEXT PRIMARY KEY CHECK (id ~ '^JORFTEXT[0-9]+$'),
    nor TEXT NOT NULL CHECK (nor <> ''),
    signed_on DATE NOT NULL,
    published_on DATE NOT NULL,
    title TEXT NOT NULL,
    -- Articles mot pour mot ; vide pour un decret d'attributions, rattache par
    -- son titre et consultable sur Legifrance.
    articles TEXT[] NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT government_decrees_dates_ordered CHECK (published_on >= signed_on)
);

-- Archives JORF deja lues : le nom porte l'horodatage, donc l'ordre.
CREATE TABLE government_decree_archives (
    name TEXT PRIMARY KEY,
    read_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO government_decrees (id, nor, signed_on, published_on, title, articles) VALUES
    ('JORFTEXT000048898744', 'HRUX2400543D', '2024-01-09', '2024-01-10', 'Décret du 9 janvier 2024 relatif à la cessation des fonctions du Gouvernement', ARRAY['Il est mis fin, sur la présentation de la démission du Gouvernement, aux fonctions de Mme Elisabeth Borne, Première ministre, et des autres membres du Gouvernement.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000048898747', 'HRUX2400540D', '2024-01-09', '2024-01-10', 'Décret du 9 janvier 2024 portant nomination du Premier ministre', ARRAY['M. Gabriel ATTAL est nommé Premier ministre.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000048931984', 'HRUX2400962D', '2024-01-11', '2024-01-12', 'Décret du 11 janvier 2024 relatif à la composition du Gouvernement', ARRAY['Sont nommés ministres :
M. Bruno LE MAIRE, ministre de l''économie, des finances et de la souveraineté industrielle et numérique ;
M. Gérald DARMANIN, ministre de l''intérieur et des outre-mer ;
Mme Catherine VAUTRIN, ministre du travail, de la santé et des solidarités ;
Mme Amélie OUDÉA-CASTÉRA, ministre de l''éducation nationale, de la jeunesse, des sports et des jeux Olympiques et Paralympiques ;
M. Marc FESNEAU, ministre de l''agriculture et de la souveraineté alimentaire ;
Mme Rachida DATI, ministre de la culture ;
M. Sébastien LECORNU, ministre des armées ;
M. Éric DUPOND-MORETTI, garde des sceaux, ministre de la justice ;
M. Stéphane SÉJOURNÉ, ministre de l''Europe et des affaires étrangères ;
M. Christophe BÉCHU, ministre de la transition écologique et de la cohésion des territoires ;
Mme Sylvie RETAILLEAU, ministre de l''enseignement supérieur et de la recherche.', 'Sont nommées ministres déléguées auprès du Premier ministre et participent au conseil des ministres :
Mme Prisca THEVENOT, chargée du renouveau démocratique, porte-parole du Gouvernement ;
Mme Marie LEBEC, chargée des relations avec le Parlement.', 'Est nommée ministre déléguée auprès du Premier ministre et participe au conseil des ministres pour les affaires relevant de ses attributions :
Mme Aurore BERGÉ, chargée de l''égalité entre les femmes et les hommes et de la lutte contre les discriminations.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000049009961', 'ECOX2401501D', '2024-01-24', '2024-01-25', 'Décret n° 2024-28 du 24 janvier 2024 relatif aux attributions du ministre de l''économie, des finances et de la souveraineté industrielle et numérique', '{}'),
    ('JORFTEXT000049010033', 'IOMX2401508D', '2024-01-24', '2024-01-25', 'Décret n° 2024-29 du 24 janvier 2024 relatif aux attributions du ministre de l''intérieur et des outre-mer', '{}'),
    ('JORFTEXT000049010090', 'TSSX2401515D', '2024-01-24', '2024-01-25', 'Décret n° 2024-30 du 24 janvier 2024 relatif aux attributions du ministre du travail, de la santé et des solidarités', '{}'),
    ('JORFTEXT000049010390', 'MENX2401523D', '2024-01-24', '2024-01-25', 'Décret n° 2024-31 du 24 janvier 2024 relatif aux attributions du ministre de l''éducation nationale, de la jeunesse, des sports et des jeux Olympiques et Paralympiques', '{}'),
    ('JORFTEXT000049010404', 'AGRX2401507D', '2024-01-24', '2024-01-25', 'Décret n° 2024-32 du 24 janvier 2024 relatif aux attributions du ministre de l''agriculture et de la souveraineté alimentaire', '{}'),
    ('JORFTEXT000049010477', 'MICX2401524D', '2024-01-24', '2024-01-25', 'Décret n° 2024-34 du 24 janvier 2024 relatif aux attributions du ministre de la culture', '{}'),
    ('JORFTEXT000049010514', 'ARMX2401532D', '2024-01-24', '2024-01-25', 'Décret n° 2024-35 du 24 janvier 2024 relatif aux attributions du ministre des armées', '{}'),
    ('JORFTEXT000049010522', 'JUSX2401535D', '2024-01-24', '2024-01-25', 'Décret n° 2024-36 du 24 janvier 2024 relatif aux attributions du garde des sceaux, ministre de la justice', '{}'),
    ('JORFTEXT000049010530', 'EAEX2401531D', '2024-01-24', '2024-01-25', 'Décret n° 2024-37 du 24 janvier 2024 relatif aux attributions du ministre de l''Europe et des affaires étrangères', '{}'),
    ('JORFTEXT000049010540', 'TREX2401533D', '2024-01-24', '2024-01-25', 'Décret n° 2024-38 du 24 janvier 2024 relatif aux attributions du ministre de la transition écologique et de la cohésion des territoires', '{}'),
    ('JORFTEXT000049010600', 'ESRX2401538D', '2024-01-24', '2024-01-25', 'Décret n° 2024-39 du 24 janvier 2024 relatif aux attributions du ministre de l''enseignement supérieur et de la recherche', '{}'),
    ('JORFTEXT000049083687', 'PRMX2402398D', '2024-02-02', '2024-02-03', 'Décret n° 2024-67 du 2 février 2024 relatif aux attributions de la ministre déléguée auprès du Premier ministre, chargée des relations avec le Parlement', '{}'),
    ('JORFTEXT000049083690', 'PRMX2402793D', '2024-02-02', '2024-02-03', 'Décret n° 2024-68 du 2 février 2024 relatif aux attributions de la ministre déléguée auprès du Premier ministre, chargée de l''égalité entre les femmes et les hommes et de la lutte contre les discriminations', '{}'),
    ('JORFTEXT000049083699', 'PRMX2402394D', '2024-02-02', '2024-02-03', 'Décret n° 2024-69 du 2 février 2024 relatif aux attributions de la ministre déléguée auprès du Premier ministre, chargée du renouveau démocratique, porte-parole du Gouvernement', '{}'),
    ('JORFTEXT000049111524', 'HRUX2404070D', '2024-02-08', '2024-02-09', 'Décret du 8 février 2024 relatif à la composition du Gouvernement', ARRAY['Sont nommés ministres :
Mme Nicole BELLOUBET, ministre de l''éducation nationale et de la jeunesse ;
M. Stanislas GUERINI, ministre de la transformation et de la fonction publiques ;
Mme Amélie OUDÉA-CASTÉRA, ministre des sports et des jeux Olympiques et Paralympiques.', 'Sont nommés ministres délégués et participent au conseil des ministres pour les affaires relevant de leurs attributions :
- auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique :
M. Roland LESCURE, chargé de l''industrie et de l''énergie ;
Mme Olivia GRÉGOIRE, chargée des entreprises, du tourisme et de la consommation ;
M. Thomas CAZENAVE, chargé des comptes publics ;
- auprès du ministre de l''intérieur et des outre-mer et du ministre de la transition écologique et de la cohésion des territoires :
Mme Dominique FAURE, chargée des collectivités territoriales et de la ruralité ;
- auprès du ministre de l''intérieur et des outre-mer :
Mme Marie GUÉVENOUX, chargée des outre-mer ;
- auprès de la ministre du travail, de la santé et des solidarités, de la ministre de l''éducation nationale et de la jeunesse et du garde des sceaux, ministre de la justice :
Mme Sarah El HAÏRY, chargée de l''enfance, de la jeunesse et des familles ;
- auprès de la ministre du travail, de la santé et des solidarités :
Mme Fadila KHATTABI, chargée des personnes âgées et des personnes handicapées ;
M. Frédéric VALLETOUX, chargé de la santé et de la prévention ;
- auprès du ministre de l''agriculture et de la souveraineté alimentaire :
Mme Agnès PANNIER-RUNACHER ;
- auprès du ministre de l''Europe et des affaires étrangères :
M. Franck RIESTER, chargé du commerce extérieur, de l''attractivité, de la francophonie et des Français de l''étranger ;
M. Jean-Noël BARROT, chargé de l''Europe ;
- auprès du ministre de la transition écologique et de la cohésion des territoires :
M. Patrice VERGRIETE, chargé des transports ;
M. Guillaume KASBARIAN, chargé du logement.', 'Sont nommés secrétaires d''État et participent au conseil des ministres pour les affaires relevant de leurs attributions :
- auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique :
Mme Marina FERRARI, chargée du numérique ;
- auprès du ministre de l''intérieur et des outre-mer et du ministre de la transition écologique et de la cohésion des territoires :
Mme Sabrina AGRESTI-ROUBACHE, chargée de la ville ;
- auprès du ministre de l''intérieur et des outre-mer :
Mme Sabrina AGRESTI-ROUBACHE, chargée de la citoyenneté ;
- auprès du ministre des armées :
Mme Patricia MIRALLÈS, chargée des anciens combattants et de la mémoire ;
- auprès du ministre de l''Europe et des affaires étrangères :
Mme Chrysoula ZACHAROPOULOU, chargée du développement et des partenariats internationaux ;
- auprès du ministre de la transition écologique et de la cohésion des territoires :
M. Hervé BERVILLE, chargé de la mer et de la biodiversité.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000049180510', 'MENX2404726D', '2024-02-21', '2024-02-22', 'Décret n° 2024-127 du 21 février 2024 relatif aux attributions du ministre de l''éducation nationale et de la jeunesse', '{}'),
    ('JORFTEXT000049180574', 'TREX2404813D', '2024-02-21', '2024-02-22', 'Décret n° 2024-130 du 21 février 2024 modifiant le décret n° 2024-38 du 24 janvier 2024 relatif aux attributions du ministre de la transition écologique et de la cohésion des territoires', '{}'),
    ('JORFTEXT000049180632', 'TFPX2404716D', '2024-02-21', '2024-02-22', 'Décret n° 2024-131 du 21 février 2024 relatif aux attributions du ministre de la transformation et de la fonction publiques', '{}'),
    ('JORFTEXT000049180663', 'SPOX2404715D', '2024-02-21', '2024-02-22', 'Décret n° 2024-132 du 21 février 2024 relatif aux attributions du ministre des sports et des jeux Olympiques et Paralympiques', '{}'),
    ('JORFTEXT000049246065', 'PRMX2404962D', '2024-03-06', '2024-03-08', 'Décret n° 2024-178 du 6 mars 2024 modifiant le décret n° 2024-69 du 2 février 2024 relatif aux attributions de la ministre déléguée auprès du Premier ministre, chargée du renouveau démocratique, porte-parole du Gouvernement', '{}'),
    ('JORFTEXT000049246082', 'ECOX2404968D', '2024-03-06', '2024-03-08', 'Décret n° 2024-179 du 6 mars 2024 relatif aux attributions du ministre délégué auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique, chargé de l''industrie et de l''énergie', '{}'),
    ('JORFTEXT000049246091', 'ECOX2404969D', '2024-03-06', '2024-03-08', 'Décret n° 2024-180 du 6 mars 2024 relatif aux attributions de la ministre déléguée auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique, chargée des entreprises, du tourisme et de la consommation', '{}'),
    ('JORFTEXT000049246100', 'ECOX2404974D', '2024-03-06', '2024-03-08', 'Décret n° 2024-181 du 6 mars 2024 relatif aux attributions du ministre délégué auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique, chargé des comptes publics', '{}'),
    ('JORFTEXT000049246110', 'ECOX2404966D', '2024-03-06', '2024-03-08', 'Décret n° 2024-182 du 6 mars 2024 relatif aux attributions de la secrétaire d''État auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique, chargée du numérique', '{}'),
    ('JORFTEXT000049246201', 'IOMX2404976D', '2024-03-06', '2024-03-08', 'Décret n° 2024-184 du 6 mars 2024 relatif aux attributions de la ministre déléguée auprès du ministre de l''intérieur et des outre-mer et du ministre de la transition écologique et de la cohésion des territoires, chargée des collectivités territoriales et de la ruralité', '{}'),
    ('JORFTEXT000049246211', 'IOMX2404978D', '2024-03-06', '2024-03-08', 'Décret n° 2024-185 du 6 mars 2024 relatif aux attributions de la ministre déléguée auprès du ministre de l''intérieur et des outre-mer, chargée des outre-mer', '{}'),
    ('JORFTEXT000049246220', 'IOMX2404971D', '2024-03-06', '2024-03-08', 'Décret n° 2024-186 du 6 mars 2024 relatif aux attributions de la secrétaire d''État auprès du ministre de l''intérieur et des outre-mer et du ministre de la transition écologique et de la cohésion des territoires, chargée de la ville, et auprès du ministre de l''intérieur et des outre-mer, chargée de la citoyenneté', '{}'),
    ('JORFTEXT000049246297', 'TSSX2404980D', '2024-03-06', '2024-03-08', 'Décret n° 2024-189 du 6 mars 2024 relatif aux attributions de la ministre déléguée auprès de la ministre du travail, de la santé et des solidarités, de la ministre de l''éducation nationale et de la jeunesse et du garde des sceaux, ministre de la justice, chargée de l''enfance, de la jeunesse et des familles', '{}'),
    ('JORFTEXT000049246308', 'TSSX2404981D', '2024-03-06', '2024-03-08', 'Décret n° 2024-190 du 6 mars 2024 relatif aux attributions de la ministre déléguée auprès de la ministre du travail, de la santé et des solidarités, chargée des personnes âgées et des personnes handicapées', '{}'),
    ('JORFTEXT000049246317', 'TSSX2404982D', '2024-03-06', '2024-03-08', 'Décret n° 2024-191 du 6 mars 2024 relatif aux attributions du ministre délégué auprès de la ministre du travail, de la santé et des solidarités, chargé de la santé et de la prévention', '{}'),
    ('JORFTEXT000049246872', 'ARMX2404972D', '2024-03-06', '2024-03-08', 'Décret n° 2024-192 du 6 mars 2024 relatif aux attributions de la secrétaire d''État auprès du ministre des armées, chargée des anciens combattants et de la mémoire', '{}'),
    ('JORFTEXT000049247022', 'EAEX2404991D', '2024-03-06', '2024-03-08', 'Décret n° 2024-194 du 6 mars 2024 relatif aux attributions du ministre délégué auprès du ministre de l''Europe et des affaires étrangères, chargé du commerce extérieur, de l''attractivité, de la francophonie et des Français de l''étranger', '{}'),
    ('JORFTEXT000049247032', 'EAEX2404994D', '2024-03-06', '2024-03-08', 'Décret n° 2024-195 du 6 mars 2024 relatif aux attributions du ministre délégué auprès du ministre de l''Europe et des affaires étrangères, chargé de l''Europe', '{}'),
    ('JORFTEXT000049247045', 'EAEX2404973D', '2024-03-06', '2024-03-08', 'Décret n° 2024-196 du 6 mars 2024 relatif aux attributions de la secrétaire d''État auprès du ministre de l''Europe et des affaires étrangères, chargée du développement et des partenariats internationaux', '{}'),
    ('JORFTEXT000049247068', 'TREX2404995D', '2024-03-06', '2024-03-08', 'Décret n° 2024-197 du 6 mars 2024 relatif aux attributions du ministre délégué auprès du ministre de la transition écologique et de la cohésion des territoires, chargé des transports', '{}'),
    ('JORFTEXT000049247077', 'TREX2404996D', '2024-03-06', '2024-03-08', 'Décret n° 2024-198 du 6 mars 2024 relatif aux attributions du ministre délégué auprès du ministre de la transition écologique et de la cohésion des territoires, chargé du logement', '{}'),
    ('JORFTEXT000049247086', 'TREX2404975D', '2024-03-06', '2024-03-08', 'Décret n° 2024-199 du 6 mars 2024 relatif aux attributions du secrétaire d''État auprès du ministre de la transition écologique et de la cohésion des territoires, chargé de la mer et de la biodiversité', '{}'),
    ('JORFTEXT000049309837', 'AGRX2404984D', '2024-03-21', '2024-03-22', 'Décret n° 2024-248 du 21 mars 2024 relatif aux attributions de la ministre déléguée auprès du ministre de l''agriculture et de la souveraineté alimentaire', '{}'),
    ('JORFTEXT000050000932', 'HRUX2420108D', '2024-07-16', '2024-07-17', 'Décret du 16 juillet 2024 relatif à la cessation des fonctions du Gouvernement', ARRAY['Il est mis fin, sur la présentation de la démission du Gouvernement, aux fonctions de M. Gabriel ATTAL, Premier ministre, et des autres membres du Gouvernement.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000050185112', 'HRUX2423485D', '2024-09-05', '2024-09-06', 'Décret du 5 septembre 2024 portant nomination du Premier ministre', ARRAY['M. Michel BARNIER est nommé Premier ministre.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000050246032', 'HRUX2424740D', '2024-09-21', '2024-09-22', 'Décret du 21 septembre 2024 relatif à la composition du Gouvernement', ARRAY['Sont nommés ministres :
M. Didier MIGAUD, garde des sceaux, ministre de la justice ;
Mme Catherine VAUTRIN, ministre du partenariat avec les territoires et de la décentralisation ;
M. Bruno RETAILLEAU, ministre de l''intérieur ;
Mme Anne GENETET, ministre de l''éducation nationale ;
M. Jean-Noël BARROT, ministre de l''Europe et des affaires étrangères ;
Mme Rachida DATI, ministre de la culture ;
M. Sébastien LECORNU, ministre des armées et des anciens combattants ;
Mme Agnès PANNIER-RUNACHER, ministre de la transition écologique, de l''énergie, du climat et de la prévention des risques ;
M. Antoine ARMAND, ministre de l''économie, des finances et de l''industrie ;
Mme Geneviève DARRIEUSSECQ, ministre de la santé et de l''accès aux soins ;
M. Paul CHRISTOPHE, ministre des solidarités, de l''autonomie et de l''égalité entre les femmes et les hommes ;
Mme Valérie LÉTARD, ministre du logement et de la rénovation urbaine ;
Mme Annie GENEVARD, ministre de l''agriculture, de la souveraineté alimentaire et de la forêt ;
Mme Astrid PANOSYAN-BOUVET, ministre du travail et de l''emploi ;
M. Gil AVÉROUS, ministre des sports, de la jeunesse et de la vie associative ;
M. Patrick HETZEL, ministre de l''enseignement supérieur et de la recherche ;
M. Guillaume KASBARIAN, ministre de la fonction publique, de la simplification et de la transformation de l''action publique ;
M. François-Noël BUFFET, ministre auprès du Premier ministre, chargé des outre-mer ;
M. Laurent SAINT-MARTIN, ministre auprès du Premier ministre, chargé du budget et des comptes publics.', 'Sont nommés ministres délégués et participent au conseil des ministres :
- Auprès du Premier ministre et du ministre de l''Europe et des affaires étrangères :
M. Benjamin HADDAD, chargé de l''Europe ;
- Auprès du Premier ministre :
Mme Nathalie DELATTRE, chargée des relations avec le Parlement ;
Mme Maud BREGEON, porte-parole du Gouvernement ;
Mme Marie-Claire CARRÈRE-GÉE, chargée de la coordination gouvernementale.', 'Sont nommés ministres délégués et participent au conseil des ministres pour les affaires relevant de leurs attributions :
- Auprès de la ministre du partenariat avec les territoires et de la décentralisation :
Mme Françoise GATEL, chargée de la ruralité, du commerce et de l''artisanat ;
M. François DUROVRAY, chargé des transports ;
M. Fabrice LOHER, chargé de la mer et de la pêche ;
- Auprès du ministre de l''intérieur :
M. Nicolas DARAGON, chargé de la sécurité du quotidien ;
- Auprès de la ministre de l''éducation nationale :
M. Alexandre PORTIER, chargé de la réussite scolaire et de l''enseignement professionnel ;
- Auprès du ministre de l''Europe et des affaires étrangères :
Mme Sophie PRIMAS, chargée du commerce extérieur et des Français de l''étranger ;
- Auprès de la ministre de la transition écologique, de l''énergie, du climat et de la prévention des risques :
Mme Olga GIVERNET, chargée de l''énergie ;
- Auprès du ministre de l''économie, des finances et de l''industrie :
M. Marc FERRACCI, chargé de l''industrie ;
Mme Marie-Agnès POUSSIER-WINSBACK, chargée de l''économie sociale et solidaire, de l''intéressement et de la participation ;
Mme Marina FERRARI, chargée de l''économie du tourisme ;
- Auprès du ministre des solidarités, de l''autonomie et de l''égalité entre les femmes et les hommes :
Mme Agnès CANAYER, chargée de la famille et de la petite enfance.', 'Sont nommés secrétaires d''État et participent au conseil des ministres pour les affaires relevant de leurs attributions :
- Auprès du ministre de l''intérieur :
M. Othman NASROU, chargé de la citoyenneté et de la lutte contre les discriminations ;
- Auprès du ministre de l''Europe et des affaires étrangères :
M. Thani MOHAMED SOILIHI, chargé de la francophonie et des partenariats internationaux ;
- Auprès du ministre de l''économie, des finances et de l''industrie :
Mme Laurence GARNIER, chargée de la consommation ;
- Auprès du ministre des solidarités, de l''autonomie et de l''égalité entre les femmes et les hommes :
Mme Salima SAA, chargée de l''égalité entre les femmes et les hommes ;
- Auprès du ministre de l''enseignement supérieur et de la recherche :
Mme Clara CHAPPAZ, chargée de l''intelligence artificielle et du numérique.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000050278229', 'HRUX2425627D', '2024-09-27', '2024-09-28', 'Décret du 27 septembre 2024 relatif à la composition du Gouvernement', ARRAY['Sont nommés ministres délégués et participent au conseil des ministres pour les affaires relevant de leurs attributions :
- auprès du ministre des armées et des anciens combattants :
M. Jean-Louis Thiériot ;
- auprès du ministre des solidarités, de l''autonomie et de l''égalité entre les femmes et les hommes :
Mme Charlotte Parmentier-Lecocq, chargée des personnes en situation de handicap.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000050329892', 'JUSX2425306D', '2024-10-10', '2024-10-11', 'Décret n° 2024-905 du 10 octobre 2024 relatif aux attributions du garde des sceaux, ministre de la justice', '{}'),
    ('JORFTEXT000050330057', 'PTDX2425316D', '2024-10-10', '2024-10-11', 'Décret n° 2024-908 du 10 octobre 2024 relatif aux attributions du ministre du partenariat avec les territoires et de la décentralisation', '{}'),
    ('JORFTEXT000050330218', 'INTX2425335D', '2024-10-10', '2024-10-11', 'Décret n° 2024-910 du 10 octobre 2024 relatif aux attributions du ministre de l''intérieur', '{}'),
    ('JORFTEXT000050330253', 'MENX2425345D', '2024-10-10', '2024-10-11', 'Décret n° 2024-911 du 10 octobre 2024 relatif aux attributions du ministre de l''éducation nationale', '{}'),
    ('JORFTEXT000050330264', 'EAEX2425173D', '2024-10-10', '2024-10-11', 'Décret n° 2024-912 du 10 octobre 2024 relatif aux attributions du ministre de l''Europe et des affaires étrangères', '{}'),
    ('JORFTEXT000050330310', 'MICX2425175D', '2024-10-10', '2024-10-11', 'Décret n° 2024-913 du 10 octobre 2024 relatif aux attributions du ministre de la culture', '{}'),
    ('JORFTEXT000050330327', 'ARMX2425177D', '2024-10-10', '2024-10-11', 'Décret n° 2024-914 du 10 octobre 2024 relatif aux attributions du ministre des armées et des anciens combattants', '{}'),
    ('JORFTEXT000050330340', 'TECX2425184D', '2024-10-10', '2024-10-11', 'Décret n° 2024-915 du 10 octobre 2024 relatif aux attributions du ministre de la transition écologique, de l''énergie, du climat et de la prévention des risques', '{}'),
    ('JORFTEXT000050330364', 'ECOX2425198D', '2024-10-10', '2024-10-11', 'Décret n° 2024-916 du 10 octobre 2024 relatif aux attributions du ministre de l''économie, des finances et de l''industrie', '{}'),
    ('JORFTEXT000050330418', 'MSAX2425336D', '2024-10-10', '2024-10-11', 'Décret n° 2024-917 du 10 octobre 2024 relatif aux attributions du ministre de la santé et de l''accès aux soins', '{}'),
    ('JORFTEXT000050330431', 'SAEX2425348D', '2024-10-10', '2024-10-11', 'Décret n° 2024-918 du 10 octobre 2024 relatif aux attributions du ministre des solidarités, de l''autonomie et de l''égalité entre les femmes et les hommes', '{}'),
    ('JORFTEXT000050330454', 'LRUX2425376D', '2024-10-10', '2024-10-11', 'Décret n° 2024-919 du 10 octobre 2024 relatif aux attributions du ministre du logement et de la rénovation urbaine', '{}'),
    ('JORFTEXT000050330470', 'AGRX2425279D', '2024-10-10', '2024-10-11', 'Décret n° 2024-920 du 10 octobre 2024 relatif aux attributions du ministre de l''agriculture, de la souveraineté alimentaire et de la forêt', '{}'),
    ('JORFTEXT000050330500', 'TEMX2425272D', '2024-10-10', '2024-10-11', 'Décret n° 2024-921 du 10 octobre 2024 relatif aux attributions du ministre du travail et de l''emploi', '{}'),
    ('JORFTEXT000050330528', 'SPOX2425305D', '2024-10-10', '2024-10-11', 'Décret n° 2024-922 du 10 octobre 2024 relatif aux attributions du ministre des sports, de la jeunesse et de la vie associative', '{}'),
    ('JORFTEXT000050330539', 'ESRX2425298D', '2024-10-10', '2024-10-11', 'Décret n° 2024-923 du 10 octobre 2024 relatif aux attributions du ministre de l''enseignement supérieur et de la recherche', '{}'),
    ('JORFTEXT000050330553', 'TFPX2425201D', '2024-10-10', '2024-10-11', 'Décret n° 2024-924 du 10 octobre 2024 relatif aux attributions du ministre de la fonction publique, de la simplification et de la transformation de l''action publique', '{}'),
    ('JORFTEXT000050330571', 'MOMX2425234D', '2024-10-10', '2024-10-11', 'Décret n° 2024-925 du 10 octobre 2024 relatif aux attributions du ministre auprès du Premier ministre, chargé des outre-mer', '{}'),
    ('JORFTEXT000050330580', 'BCPX2425236D', '2024-10-10', '2024-10-11', 'Décret n° 2024-926 du 10 octobre 2024 relatif aux attributions du ministre auprès du Premier ministre, chargé du budget et des comptes publics', '{}'),
    ('JORFTEXT000050474816', 'PRMX2427979D', '2024-11-07', '2024-11-08', 'Décret n° 2024-980 du 7 novembre 2024 relatif aux attributions du ministre délégué auprès du Premier ministre et du ministre de l''Europe et des affaires étrangères, chargé de l''Europe', '{}'),
    ('JORFTEXT000050474828', 'PRMX2427984D', '2024-11-07', '2024-11-08', 'Décret n° 2024-981 du 7 novembre 2024 relatif aux attributions de la ministre déléguée auprès du Premier ministre, chargée des relations avec le Parlement', '{}'),
    ('JORFTEXT000050474833', 'PRMX2427989D', '2024-11-07', '2024-11-08', 'Décret n° 2024-982 du 7 novembre 2024 relatif aux attributions de la ministre déléguée auprès du Premier ministre, porte-parole du Gouvernement', '{}'),
    ('JORFTEXT000050474839', 'PRMX2427990D', '2024-11-07', '2024-11-08', 'Décret n° 2024-983 du 7 novembre 2024 relatif aux attributions de la ministre déléguée auprès du Premier ministre, chargée de la coordination gouvernementale', '{}'),
    ('JORFTEXT000050474904', 'PTDX2427992D', '2024-11-07', '2024-11-08', 'Décret n° 2024-985 du 7 novembre 2024 relatif aux attributions de la ministre déléguée auprès de la ministre du partenariat avec les territoires et de la décentralisation, chargée de la ruralité, du commerce et de l''artisanat', '{}'),
    ('JORFTEXT000050474912', 'PTDX2427976D', '2024-11-07', '2024-11-08', 'Décret n° 2024-986 du 7 novembre 2024 relatif aux attributions du ministre délégué auprès de la ministre du partenariat avec les territoires et de la décentralisation, chargé des transports', '{}'),
    ('JORFTEXT000050474920', 'PTDX2427987D', '2024-11-07', '2024-11-08', 'Décret n° 2024-987 du 7 novembre 2024 relatif aux attributions du ministre délégué auprès de la ministre du partenariat avec les territoires et de la décentralisation, chargé de la mer et de la pêche', '{}'),
    ('JORFTEXT000050475171', 'INTX2427988D', '2024-11-07', '2024-11-08', 'Décret n° 2024-988 du 7 novembre 2024 relatif aux attributions du ministre délégué auprès du ministre de l''intérieur, chargé de la sécurité du quotidien', '{}'),
    ('JORFTEXT000050475179', 'INTX2428047D', '2024-11-07', '2024-11-08', 'Décret n° 2024-989 du 7 novembre 2024 relatif aux attributions du secrétaire d''État auprès du ministre de l''intérieur, chargé de la citoyenneté et de la lutte contre les discriminations', '{}'),
    ('JORFTEXT000050475192', 'MENX2427991D', '2024-11-07', '2024-11-08', 'Décret n° 2024-990 du 7 novembre 2024 relatif aux attributions du ministre délégué auprès de la ministre de l''éducation nationale, chargé de la réussite scolaire et de l''enseignement professionnel', '{}'),
    ('JORFTEXT000050475201', 'EAEX2428004D', '2024-11-07', '2024-11-08', 'Décret n° 2024-991 du 7 novembre 2024 relatif aux attributions de la ministre déléguée auprès du ministre de l''Europe et des affaires étrangères, chargée du commerce extérieur et des Français de l''étranger', '{}'),
    ('JORFTEXT000050475209', 'EAEX2428041D', '2024-11-07', '2024-11-08', 'Décret n° 2024-992 du 7 novembre 2024 relatif aux attributions du secrétaire d''État auprès du ministre de l''Europe et des affaires étrangères, chargé de la francophonie et des partenariats internationaux', '{}'),
    ('JORFTEXT000050475264', 'ARMX2428040D', '2024-11-07', '2024-11-08', 'Décret n° 2024-994 du 7 novembre 2024 relatif aux attributions du ministre délégué auprès du ministre des armées et des anciens combattants', '{}'),
    ('JORFTEXT000050475338', 'TECX2427986D', '2024-11-07', '2024-11-08', 'Décret n° 2024-996 du 7 novembre 2024 relatif aux attributions de la ministre déléguée auprès de la ministre de la transition écologique, de l''énergie, du climat et de la prévention des risques, chargée de l''énergie', '{}'),
    ('JORFTEXT000050475347', 'ECOX2428020D', '2024-11-07', '2024-11-08', 'Décret n° 2024-997 du 7 novembre 2024 relatif aux attributions du ministre délégué auprès du ministre de l''économie, des finances et de l''industrie, chargé de l''industrie', '{}'),
    ('JORFTEXT000050475355', 'ECOX2428067D', '2024-11-07', '2024-11-08', 'Décret n° 2024-998 du 7 novembre 2024 relatif aux attributions de la ministre déléguée auprès du ministre de l''économie, des finances et de l''industrie, chargée de l''économie sociale et solidaire, de l''intéressement et de la participation', '{}'),
    ('JORFTEXT000050475363', 'ECOX2428069D', '2024-11-07', '2024-11-08', 'Décret n° 2024-999 du 7 novembre 2024 relatif aux attributions de la ministre déléguée auprès du ministre de l''économie, des finances et de l''industrie, chargée de l''économie du tourisme', '{}'),
    ('JORFTEXT000050475371', 'ECOX2428034D', '2024-11-07', '2024-11-08', 'Décret n° 2024-1000 du 7 novembre 2024 relatif aux attributions de la secrétaire d''État auprès du ministre de l''économie, des finances et de l''industrie, chargée de la consommation', '{}'),
    ('JORFTEXT000050475462', 'SAEX2428071D', '2024-11-07', '2024-11-08', 'Décret n° 2024-1001 du 7 novembre 2024 relatif aux attributions de la ministre déléguée auprès du ministre des solidarités, de l''autonomie et de l''égalité entre les femmes et les hommes, chargée de la famille et de la petite enfance', '{}'),
    ('JORFTEXT000050475470', 'SAEX2428043D', '2024-11-07', '2024-11-08', 'Décret n° 2024-1002 du 7 novembre 2024 relatif aux attributions de la ministre déléguée auprès du ministre des solidarités, de l''autonomie et de l''égalité entre les femmes et les hommes, chargée des personnes en situation de handicap', '{}'),
    ('JORFTEXT000050475477', 'SAEX2428024D', '2024-11-07', '2024-11-08', 'Décret n° 2024-1003 du 7 novembre 2024 relatif aux attributions de la secrétaire d''Etat auprès du ministre des solidarités, de l''autonomie et de l''égalité entre les femmes et les hommes, chargée de l''égalité entre les femmes et les hommes', '{}'),
    ('JORFTEXT000050475529', 'ESRX2427982D', '2024-11-07', '2024-11-08', 'Décret n° 2024-1005 du 7 novembre 2024 relatif aux attributions de la secrétaire d''État auprès du ministre de l''enseignement supérieur et de la recherche, chargée de l''intelligence artificielle et du numérique', '{}'),
    ('JORFTEXT000050748889', 'HRUX2433150D', '2024-12-05', '2024-12-06', 'Décret du 5 décembre 2024 relatif à la cessation des fonctions du Gouvernement', ARRAY['Il est mis fin, sur la présentation de la démission du Gouvernement, aux fonctions de M. Michel Barnier, Premier ministre, et des autres membres du Gouvernement.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000050774288', 'HRUX2433983D', '2024-12-13', '2024-12-14', 'Décret du 13 décembre 2024 portant nomination du Premier ministre', ARRAY['M. François BAYROU est nommé Premier ministre.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000050822328', 'HRUX2434811D', '2024-12-23', '2024-12-24', 'Décret du 23 décembre 2024 relatif à la composition du Gouvernement', ARRAY['Sont nommés ministres :
Mme Elisabeth BORNE, ministre d''Etat, ministre de l''éducation nationale, de l''enseignement supérieur et de la recherche ;
M. Manuel VALLS, ministre d''Etat, ministre des outre-mer ;
M. Gérald DARMANIN, ministre d''Etat, garde des sceaux, ministre de la justice ;
M. Bruno RETAILLEAU, ministre d''Etat, ministre de l''intérieur ;
Mme Catherine VAUTRIN, ministre du travail, de la santé, des solidarités et des familles ;
M. Eric LOMBARD, ministre de l''économie, des finances et de la souveraineté industrielle et numérique ;
M. Sébastien LECORNU, ministre des armées ;
Mme Rachida DATI, ministre de la culture ;
M. François REBSAMEN, ministre de l''aménagement du territoire et de la décentralisation ;
M. Jean-Noël BARROT, ministre de l''Europe et des affaires étrangères ;
Mme Agnès PANNIER-RUNACHER, ministre de la transition écologique, de la biodiversité, de la forêt, de la mer et de la pêche ;
Mme Annie GENEVARD, ministre de l''agriculture et de la souveraineté alimentaire ;
M. Laurent MARCANGELI, ministre de l''action publique, de la fonction publique et de la simplification ;
Mme Marie BARSACQ, ministre des sports, de la jeunesse et de la vie associative.', 'Sont nommés ministres délégués auprès du Premier ministre et participent au conseil des ministres :
M. Patrick MIGNOLA, chargé des relations avec le Parlement ;
Mme Sophie PRIMAS, porte-parole du Gouvernement.', 'Sont nommés et participent au conseil des ministres pour les affaires relevant de leurs attributions :
Auprès du Premier ministre :
Mme Aurore BERGÉ, ministre déléguée chargée de l''égalité entre les femmes et les hommes et de la lutte contre les discriminations ;
- Auprès de la ministre d''Etat, ministre de l''éducation nationale, de l''enseignement supérieur et de la recherche :
M. Philippe BAPTISTE, ministre chargé de l''enseignement supérieur et de la recherche ;
- Auprès du ministre d''Etat, ministre de l''intérieur :
M. François-Noël BUFFET, ministre ;
- Auprès de la ministre du travail, de la santé, de la solidarité et des familles :
Mme Astrid PANOSYAN-BOUVET, ministre chargée du travail et de l''emploi ;
M. Yannick NEUDER, ministre chargé de la santé et de l''accès aux soins ;
Mme Charlotte PARMENTIER-LECOCQ, ministre déléguée chargée de l''autonomie et du handicap ;
- Auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique :
Mme Amélie de MONTCHALIN, ministre chargée des comptes publics ;
M. Marc FERRACCI, ministre chargé de l''industrie et de l''énergie ;
Mme Véronique LOUWAGIE, ministre déléguée chargée du commerce, de l''artisanat, des petites et moyennes entreprises et de l''économie sociale et solidaire ;
Mme Clara CHAPPAZ, ministre déléguée chargée de l''intelligence artificielle et du numérique ;
Mme Nathalie DELATTRE, ministre déléguée chargée du tourisme ;
- Auprès du ministre des armées :
Mme Patricia MIRALLÈS, ministre déléguée chargée de la mémoire et des anciens combattants ;
- Auprès du ministre de l''aménagement du territoire et de la décentralisation :
Mme Valérie LÉTARD, ministre chargée du logement ;
M. Philippe TABAROT, ministre chargé des transports ;
Mme Françoise GATEL, ministre déléguée chargée de la ruralité ;
Mme Juliette MÉADEL, ministre déléguée chargée de la ville ;
- Auprès du ministre de l''Europe et des affaires étrangères :
M. Benjamin HADDAD, ministre délégué chargé de l''Europe ;
M. Laurent SAINT-MARTIN, ministre délégué chargé du commerce extérieur et des Français de l''étranger ;
M. Thani MOHAMED SOILIHI, ministre délégué chargé de la francophonie et des partenariats internationaux.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000050959803', 'MENX2500166D', '2025-01-08', '2025-01-09', 'Décret n° 2025-11 du 8 janvier 2025 relatif aux attributions du ministre d''État, ministre de l''éducation nationale, de l''enseignement supérieur et de la recherche', '{}'),
    ('JORFTEXT000050959814', 'MENX2500169D', '2025-01-08', '2025-01-09', 'Décret n° 2025-12 du 8 janvier 2025 relatif aux attributions du ministre auprès de la ministre d''État, ministre de l''éducation nationale, de l''enseignement supérieur et de la recherche, chargé de l''enseignement supérieur et de la recherche', '{}'),
    ('JORFTEXT000050959822', 'MOMX2500199D', '2025-01-08', '2025-01-09', 'Décret n° 2025-13 du 8 janvier 2025 relatif aux attributions du ministre d''État, ministre des outre-mer', '{}'),
    ('JORFTEXT000050959831', 'JUSX2500204D', '2025-01-08', '2025-01-09', 'Décret n° 2025-14 du 8 janvier 2025 relatif aux attributions du ministre d''État, garde des sceaux, ministre de la justice', '{}'),
    ('JORFTEXT000050959843', 'INTX2500193D', '2025-01-08', '2025-01-09', 'Décret n° 2025-15 du 8 janvier 2025 relatif aux attributions du ministre d''État, ministre de l''intérieur', '{}'),
    ('JORFTEXT000050959861', 'INTX2500196D', '2025-01-08', '2025-01-09', 'Décret n° 2025-16 du 8 janvier 2025 relatif aux attributions du ministre auprès du ministre d''État, ministre de l''intérieur', '{}'),
    ('JORFTEXT000050959885', 'TSSX2500184D', '2025-01-08', '2025-01-09', 'Décret n° 2025-17 du 8 janvier 2025 relatif aux attributions du ministre du travail, de la santé, des solidarités et des familles', '{}'),
    ('JORFTEXT000050959900', 'TSSX2500176D', '2025-01-08', '2025-01-09', 'Décret n° 2025-18 du 8 janvier 2025 relatif aux attributions de la ministre auprès de la ministre du travail, de la santé, des solidarités et des familles, chargée du travail et de l''emploi', '{}'),
    ('JORFTEXT000050959907', 'TSSX2500179D', '2025-01-08', '2025-01-09', 'Décret n° 2025-19 du 8 janvier 2025 relatif aux attributions du ministre auprès de la ministre du travail, de la santé, des solidarités et des familles, chargé de la santé et de l''accès aux soins', '{}'),
    ('JORFTEXT000050959974', 'ECOX2500189D', '2025-01-08', '2025-01-09', 'Décret n° 2025-20 du 8 janvier 2025 relatif aux attributions du ministre de l''économie, des finances et de la souveraineté industrielle et numérique', '{}'),
    ('JORFTEXT000050960002', 'ECOX2500181D', '2025-01-08', '2025-01-09', 'Décret n° 2025-21 du 8 janvier 2025 relatif aux attributions de la ministre auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique, chargée des comptes publics', '{}'),
    ('JORFTEXT000050960009', 'ECOX2500183D', '2025-01-08', '2025-01-09', 'Décret n° 2025-22 du 8 janvier 2025 relatif aux attributions du ministre auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique, chargé de l''industrie et de l''énergie', '{}'),
    ('JORFTEXT000050960068', 'ARMX2500197D', '2025-01-08', '2025-01-09', 'Décret n° 2025-23 du 8 janvier 2025 relatif aux attributions du ministre des armées', '{}'),
    ('JORFTEXT000050960089', 'MICX2500206D', '2025-01-08', '2025-01-09', 'Décret n° 2025-24 du 8 janvier 2025 relatif aux attributions du ministre de la culture', '{}'),
    ('JORFTEXT000050960104', 'ATDX2500192D', '2025-01-08', '2025-01-09', 'Décret n° 2025-25 du 8 janvier 2025 relatif aux attributions du ministre de l''aménagement du territoire et de la décentralisation', '{}'),
    ('JORFTEXT000050960118', 'ATDX2500186D', '2025-01-08', '2025-01-09', 'Décret n° 2025-26 du 8 janvier 2025 relatif aux attributions de la ministre auprès du ministre de l''aménagement du territoire et de la décentralisation, chargée du logement', '{}'),
    ('JORFTEXT000050960125', 'ATDX2500187D', '2025-01-08', '2025-01-09', 'Décret n° 2025-27 du 8 janvier 2025 relatif aux attributions du ministre auprès du ministre de l''aménagement du territoire et de la décentralisation, chargé des transports', '{}'),
    ('JORFTEXT000050960155', 'EAEX2500198D', '2025-01-08', '2025-01-09', 'Décret n° 2025-28 du 8 janvier 2025 relatif aux attributions du ministre de l''Europe et des affaires étrangères', '{}'),
    ('JORFTEXT000050960172', 'TECX2500185D', '2025-01-08', '2025-01-09', 'Décret n° 2025-29 du 8 janvier 2025 relatif aux attributions du ministre de la transition écologique, de la biodiversité, de la forêt, de la mer et de la pêche', '{}'),
    ('JORFTEXT000050960199', 'AGRX2500191D', '2025-01-08', '2025-01-09', 'Décret n° 2025-30 du 8 janvier 2025 relatif aux attributions du ministre de l''agriculture et de la souveraineté alimentaire', '{}'),
    ('JORFTEXT000050960210', 'APFX2500188D', '2025-01-08', '2025-01-09', 'Décret n° 2025-31 du 8 janvier 2025 relatif aux attributions du ministre de l''action publique, de la fonction publique et de la simplification', '{}'),
    ('JORFTEXT000050960228', 'SPOX2500194D', '2025-01-08', '2025-01-09', 'Décret n° 2025-32 du 8 janvier 2025 relatif aux attributions du ministre des sports, de la jeunesse et de la vie associative', '{}'),
    ('JORFTEXT000051105880', 'PRMX2502693D', '2025-01-31', '2025-02-01', 'Décret n° 2025-87 du 31 janvier 2025 relatif aux attributions du ministre délégué auprès du Premier ministre, chargé des relations avec le Parlement', '{}'),
    ('JORFTEXT000051105885', 'PRMX2502700D', '2025-01-31', '2025-02-01', 'Décret n° 2025-88 du 31 janvier 2025 relatif aux attributions de la ministre déléguée auprès du Premier ministre, porte-parole du Gouvernement', '{}'),
    ('JORFTEXT000051105891', 'PRMX2502705D', '2025-01-31', '2025-02-01', 'Décret n° 2025-89 du 31 janvier 2025 relatif aux attributions de la ministre déléguée auprès du Premier ministre, chargée de l''égalité entre les femmes et les hommes et de la lutte contre les discriminations', '{}'),
    ('JORFTEXT000051106243', 'TSSX2502697D', '2025-01-31', '2025-02-01', 'Décret n° 2025-90 du 31 janvier 2025 relatif aux attributions de la ministre déléguée auprès de la ministre du travail, de la santé, des solidarités et des familles, chargée de l''autonomie et du handicap', '{}'),
    ('JORFTEXT000051106270', 'ECOX2502688D', '2025-01-31', '2025-02-01', 'Décret n° 2025-91 du 31 janvier 2025 relatif aux attributions de la ministre déléguée auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique, chargée du commerce, de l''artisanat, des petites et moyennes entreprises et de l''économie sociale et solidaire', '{}'),
    ('JORFTEXT000051106278', 'ECOX2502698D', '2025-01-31', '2025-02-01', 'Décret n° 2025-92 du 31 janvier 2025 relatif aux attributions de la ministre déléguée auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique, chargée de l''intelligence artificielle et du numérique', '{}'),
    ('JORFTEXT000051106286', 'ECOX2502703D', '2025-01-31', '2025-02-01', 'Décret n° 2025-93 du 31 janvier 2025 relatif aux attributions de la ministre déléguée auprès du ministre de l''économie, des finances et de la souveraineté industrielle et numérique, chargée du tourisme', '{}'),
    ('JORFTEXT000051106323', 'ARMX2502694D', '2025-01-31', '2025-02-01', 'Décret n° 2025-94 du 31 janvier 2025 relatif aux attributions de la ministre déléguée auprès du ministre des armées, chargée de la mémoire et des anciens combattants', '{}'),
    ('JORFTEXT000051106365', 'ATDX2502695D', '2025-01-31', '2025-02-01', 'Décret n° 2025-96 du 31 janvier 2025 relatif aux attributions de la ministre déléguée auprès du ministre de l''aménagement du territoire et de la décentralisation, chargée de la ruralité', '{}'),
    ('JORFTEXT000051106373', 'ATDX2502696D', '2025-01-31', '2025-02-01', 'Décret n° 2025-97 du 31 janvier 2025 relatif aux attributions de la ministre déléguée auprès du ministre de l''aménagement du territoire et de la décentralisation, chargée de la ville', '{}'),
    ('JORFTEXT000051106485', 'EAEX2502692D', '2025-01-31', '2025-02-01', 'Décret n° 2025-98 du 31 janvier 2025 relatif aux attributions du ministre délégué auprès du ministre de l''Europe et des affaires étrangères, chargé de l''Europe', '{}'),
    ('JORFTEXT000051106497', 'EAEX2502686D', '2025-01-31', '2025-02-01', 'Décret n° 2025-99 du 31 janvier 2025 relatif aux attributions du ministre délégué auprès du ministre de l''Europe et des affaires étrangères, chargé du commerce extérieur et des Français de l''étranger', '{}'),
    ('JORFTEXT000051106505', 'EAEX2502682D', '2025-01-31', '2025-02-01', 'Décret n° 2025-100 du 31 janvier 2025 relatif aux attributions du ministre délégué auprès du ministre de l''Europe et des affaires étrangères, chargé de la francophonie et des partenariats internationaux', '{}'),
    ('JORFTEXT000052221929', 'HRUX2525242D', '2025-09-09', '2025-09-10', 'Décret du 9 septembre 2025 relatif à la cessation des fonctions du Gouvernement', ARRAY['Il est mis fin, sur la présentation de la démission du Gouvernement, aux fonctions de M. François BAYROU, Premier ministre, et des autres membres du Gouvernement.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000052221932', 'HRUX2525354D', '2025-09-09', '2025-09-10', 'Décret du 9 septembre 2025 portant nomination du Premier ministre', ARRAY['M. Sébastien LECORNU est nommé Premier ministre.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000052355163', 'HRUX2527171D', '2025-10-05', '2025-10-05', 'Décret du 5 octobre 2025 relatif à la composition du Gouvernement', ARRAY['Sont nommés ministres :
Mme Elisabeth BORNE, ministre d''Etat, ministre de l''éducation nationale, de l''enseignement supérieur et de la recherche ;
M. Manuel VALLS, ministre d''Etat, ministre des outre-mer ;
M. Gérald DARMANIN, ministre d''Etat, garde des sceaux, ministre de la justice ;
M. Bruno RETAILLEAU, ministre d''Etat, ministre de l''intérieur ;
M. Bruno LE MAIRE, ministre d''Etat, ministre des armées et des anciens combattants ;
Mme Catherine VAUTRIN, ministre du travail, de la santé, des solidarités, des familles, de l''autonomie et des personnes handicapées ;
Mme Rachida DATI, ministre de la culture ;
M. Roland LESCURE, ministre de l''économie, des finances et de la souveraineté industrielle et énergétique ;
M. Jean-Noël BARROT, ministre de l''Europe et des affaires étrangères ;
M. Eric WOERTH, ministre de l''aménagement du territoire, de la décentralisation et du logement ;
Mme Agnès PANNIER-RUNACHER, ministre de la transition écologique, de la biodiversité, de la forêt, de la mer et de la pêche ;
Mme Annie GENEVARD, ministre de l''agriculture et de la souveraineté alimentaire ;
Mme Amélie de MONTCHALIN, ministre des comptes publics ;
Mme Naïma MOUTCHOU, ministre de la transformation et la fonction publiques, de l''intelligence artificielle et du numérique ;
M. Philippe TABAROT, ministre des transports ;
Mme Marina FERRARI, ministre des sports, de la jeunesse et de la vie associative.', 'Sont nommés ministres délégués auprès du Premier ministre et participent au conseil des ministres :
Mme Aurore BERGÉ, chargée de l''égalité entre les femmes et les hommes et de la lutte contre les discriminations, porte-parole du Gouvernement ;
M. Mathieu LEFÈVRE, chargé des relations avec le Parlement.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000052367030', 'HRUX2527269D', '2025-10-06', '2025-10-07', 'Décret du 6 octobre 2025 relatif à la cessation des fonctions du Gouvernement', ARRAY['Il est mis fin, sur la présentation de la démission du Gouvernement, aux fonctions de M. Sébastien LECORNU, Premier ministre, et des autres membres du Gouvernement.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000052380519', 'HRUX2527915D', '2025-10-10', '2025-10-11', 'Décret du 10 octobre 2025 portant nomination du Premier ministre', ARRAY['M. Sébastien LECORNU est nommé Premier ministre.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000052382035', 'HRUX2527927D', '2025-10-12', '2025-10-13', 'Décret du 12 octobre 2025 relatif à la composition du Gouvernement', ARRAY['Sont nommés ministres :
M. Laurent NUNEZ, ministre de l''intérieur ;
Mme Catherine VAUTRIN, ministre des armées et des anciens combattants ;
M. Jean-Pierre FARANDOU, ministre du travail et des solidarités ;
Mme Monique BARBUT, ministre de la transition écologique, de la biodiversité et des négociations internationales sur le climat et la nature ;
M. Gérald DARMANIN, garde des sceaux, ministre de la justice ;
M. Roland LESCURE, ministre de l''économie, des finances et de la souveraineté industrielle, énergétique et numérique ;
M. Serge PAPIN, ministre des petites et moyennes entreprises, du commerce, de l''artisanat, du tourisme et du pouvoir d''achat ;
Mme Annie GENEVARD, ministre de l''agriculture, de l''agro-alimentaire et de la souveraineté alimentaire ;
M. Edouard GEFFRAY, ministre de l''éducation nationale ;
M. Jean-Noël BARROT, ministre de l''Europe et des affaires étrangères ;
Mme Rachida DATI, ministre de la culture ;
Mme Stéphanie RIST, ministre de la santé, des familles, de l''autonomie et des personnes handicapées ;
Mme Naïma MOUTCHOU, ministre des outre-mer ;
Mme Françoise GATEL, ministre de l''aménagement du territoire et de la décentralisation ;
Mme Amélie de MONTCHALIN, ministre de l''action et des comptes publics ;
M. Philippe BAPTISTE, ministre de l''enseignement supérieur, de la recherche et de l''espace ;
Mme Marina FERRARI, ministre des sports, de la jeunesse et de la vie associative ;
M. Philippe TABAROT, ministre des transports ;
M. Vincent JEANBRUN, ministre de la ville et du logement.', 'Sont nommés ministres délégués auprès du Premier ministre et participent au conseil des ministres :
M. Laurent PANIFOUS, chargé des relations avec le Parlement ;
Mme Maud BREGEON, porte-parole du Gouvernement.', 'Sont nommés ministres délégués et participent au conseil des ministres pour les affaires relevant de leurs attributions :
- Auprès du Premier ministre :
Mme Aurore BERGÉ, chargée de l''égalité entre les femmes et les hommes et de la lutte contre les discriminations ;
- Auprès du ministre de l''intérieur :
Mme Marie-Pierre VEDRENNE ;
- Auprès de la ministre des armées et des anciens combattants :
Mme Alice RUFO ;
- Auprès de la ministre de la transition écologique, de la biodiversité et des négociations internationales sur le climat et la nature :
Mme Catherine CHABAUD, chargée de la mer et de la pêche ;
M. Mathieu LEFÈVRE, chargé de la transition écologique ;
- Auprès du ministre de l''économie, des finances et de la souveraineté industrielle, énergétique et numérique :
M. Sébastien MARTIN, chargé de l''industrie ;
Mme Anne Le HÉNANFF, chargée de l''intelligence artificielle et du numérique ;
- Auprès du ministre de l''Europe et des affaires étrangères :
M. Benjamin HADDAD, chargé de l''Europe ;
M. Nicolas FORISSIER, chargé du commerce extérieur et de l''attractivité ;
Mme Eléonore CAROIT, chargée de la francophonie, des partenariats internationaux et des Français de l''étranger ;
- Auprès de la ministre de la santé, des familles, de l''autonomie et des personnes handicapées :
Mme Charlotte PARMENTIER-LECOCQ, chargée de l''autonomie et des personnes handicapées ;
- Auprès de la ministre de l''aménagement du territoire et de la décentralisation :
M. Michel FOURNIER, chargé de la ruralité ;
- Auprès de la ministre de l''action et des comptes publics :
M. David AMIEL, chargé de la fonction publique et de la réforme de l''Etat.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000052456202', 'INTX2529134D', '2025-10-29', '2025-10-30', 'Décret n° 2025-995 du 29 octobre 2025 relatif aux attributions du ministre de l''intérieur', '{}'),
    ('JORFTEXT000052456545', 'ARMX2529251D', '2025-10-29', '2025-10-30', 'Décret n° 2025-999 du 29 octobre 2025 relatif aux attributions du ministre des armées et des anciens combattants', '{}'),
    ('JORFTEXT000052456634', 'TRSX2529144D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1001 du 29 octobre 2025 relatif aux attributions du ministre du travail et des solidarités', '{}'),
    ('JORFTEXT000052456796', 'TECX2529146D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1004 du 29 octobre 2025 relatif aux attributions du ministre de la transition écologique, de la biodiversité et des négociations internationales sur le climat et la nature', '{}'),
    ('JORFTEXT000052456877', 'JUSX2529141D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1007 du 29 octobre 2025 relatif aux attributions du garde des sceaux, ministre de la justice', '{}'),
    ('JORFTEXT000052456919', 'ECOX2529153D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1009 du 29 octobre 2025 relatif aux attributions du ministre de l''économie, des finances et de la souveraineté industrielle, énergétique et numérique', '{}'),
    ('JORFTEXT000052456965', 'PMEX2529253D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1010 du 29 octobre 2025 relatif aux attributions du ministre des petites et moyennes entreprises, du commerce, de l''artisanat, du tourisme et du pouvoir d''achat', '{}'),
    ('JORFTEXT000052456980', 'AGRX2529206D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1011 du 29 octobre 2025 relatif aux attributions du ministre de l''agriculture, de l''agro-alimentaire et de la souveraineté alimentaire', '{}'),
    ('JORFTEXT000052457013', 'MENX2529132D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1012 du 29 octobre 2025 relatif aux attributions du ministre de l''éducation nationale', '{}'),
    ('JORFTEXT000052457024', 'EAEX2529123D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1013 du 29 octobre 2025 relatif aux attributions du ministre de l''Europe et des affaires étrangères', '{}'),
    ('JORFTEXT000052457068', 'MICX2529325D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1016 du 29 octobre 2025 relatif aux attributions du ministre de la culture', '{}'),
    ('JORFTEXT000052457091', 'SFHX2529163D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1017 du 29 octobre 2025 relatif aux attributions du ministre de la santé, des familles, de l''autonomie et des personnes handicapées', '{}'),
    ('JORFTEXT000052457177', 'MOMX2529167D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1018 du 29 octobre 2025 relatif aux attributions du ministre des outre-mer', '{}'),
    ('JORFTEXT000052457190', 'ATDX2529234D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1019 du 29 octobre 2025 relatif aux attributions du ministre de l''aménagement du territoire et de la décentralisation', '{}'),
    ('JORFTEXT000052457210', 'CPPX2529232D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1020 du 29 octobre 2025 relatif aux attributions du ministre de l''action et des comptes publics', '{}'),
    ('JORFTEXT000052457282', 'ESRX2529156D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1021 du 29 octobre 2025 relatif aux attributions du ministre de l''enseignement supérieur, de la recherche et de l''espace', '{}'),
    ('JORFTEXT000052457420', 'SPOX2529160D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1022 du 29 octobre 2025 relatif aux attributions du ministre des sports, de la jeunesse et de la vie associative', '{}'),
    ('JORFTEXT000052457484', 'TRAX2529228D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1024 du 29 octobre 2025 relatif aux attributions du ministre des transports', '{}'),
    ('JORFTEXT000052457568', 'VLOX2529230D', '2025-10-29', '2025-10-30', 'Décret n° 2025-1025 du 29 octobre 2025 relatif aux attributions du ministre de la ville et du logement', '{}'),
    ('JORFTEXT000052822441', 'PRMX2529329D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1108 du 21 novembre 2025 relatif aux attributions du ministre délégué auprès du Premier ministre, chargé des relations avec le Parlement', '{}'),
    ('JORFTEXT000052822446', 'PRMX2529331D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1109 du 21 novembre 2025 relatif aux attributions de la ministre déléguée auprès du Premier ministre, porte-parole du Gouvernement', '{}'),
    ('JORFTEXT000052822452', 'PRMX2529334D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1110 du 21 novembre 2025 relatif aux attributions de la ministre déléguée auprès du Premier ministre, chargée de l''égalité entre les femmes et les hommes et de la lutte contre les discriminations', '{}'),
    ('JORFTEXT000052822464', 'INTX2529182D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1111 du 21 novembre 2025 relatif aux attributions de la ministre déléguée auprès du ministre de l''intérieur', '{}'),
    ('JORFTEXT000052822473', 'ARMX2529252D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1112 du 21 novembre 2025 relatif aux attributions de la ministre déléguée auprès de la ministre des armées et des anciens combattants', '{}'),
    ('JORFTEXT000052822507', 'TECX2529169D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1114 du 21 novembre 2025 relatif aux attributions de la ministre déléguée auprès de la ministre de la transition écologique, de la biodiversité et des négociations internationales sur le climat et la nature, chargée de la mer et de la pêche', '{}'),
    ('JORFTEXT000052822515', 'TECX2529170D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1115 du 21 novembre 2025 relatif aux attributions du ministre délégué auprès de la ministre de la transition écologique, de la biodiversité et des négociations internationales sur le climat et la nature, chargé de la transition écologique', '{}'),
    ('JORFTEXT000052822724', 'ECOX2529185D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1117 du 21 novembre 2025 relatif aux attributions du ministre délégué auprès du ministre de l''économie, des finances et de la souveraineté industrielle, énergétique et numérique, chargé de l''industrie', '{}'),
    ('JORFTEXT000052822732', 'ECOX2529173D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1118 du 21 novembre 2025 relatif aux attributions de la ministre déléguée auprès du ministre de l''économie, des finances et de la souveraineté industrielle, énergétique et numérique, chargée de l''intelligence artificielle et du numérique', '{}'),
    ('JORFTEXT000052822814', 'EAEX2529137D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1119 du 21 novembre 2025 relatif aux attributions du ministre délégué auprès du ministre de l''Europe et des affaires étrangères, chargé de l''Europe', '{}'),
    ('JORFTEXT000052822826', 'EAEX2529154D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1120 du 21 novembre 2025 relatif aux attributions du ministre délégué auprès du ministre de l''Europe et des affaires étrangères, chargé du commerce extérieur et de l''attractivité', '{}'),
    ('JORFTEXT000052822832', 'EAEX2529180D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1121 du 21 novembre 2025 relatif aux attributions de la ministre déléguée auprès du ministre de l''Europe et des affaires étrangères, chargée de la francophonie, des partenariats internationaux et des Français de l''étranger', '{}'),
    ('JORFTEXT000052822860', 'SFHX2529174D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1122 du 21 novembre 2025 relatif aux attributions de la ministre déléguée auprès de la ministre de la santé, des familles, de l''autonomie et des personnes handicapées, chargée de l''autonomie et des personnes handicapées', '{}'),
    ('JORFTEXT000052822923', 'ATDX2529291D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1124 du 21 novembre 2025 relatif aux attributions du ministre délégué auprès de la ministre de l''aménagement du territoire et de la décentralisation, chargé de la ruralité', '{}'),
    ('JORFTEXT000052822932', 'CPPX2529235D', '2025-11-21', '2025-11-23', 'Décret n° 2025-1125 du 21 novembre 2025 relatif aux attributions du ministre délégué auprès de la ministre de l''action et des comptes publics, chargé de la fonction publique et de la réforme de l''Etat', '{}'),
    ('JORFTEXT000053043152', 'ECOX2533931D', '2025-12-17', '2025-12-18', 'Décret n° 2025-1231 du 17 décembre 2025 modifiant le décret n° 2025-1009 du 29 octobre 2025 relatif aux attributions du ministre de l''économie, des finances et de la souveraineté industrielle, énergétique et numérique', '{}'),
    ('JORFTEXT000053525953', 'HRUX2605372D', '2026-02-22', '2026-02-22', 'Décret du 22 février 2026 relatif à la composition du Gouvernement', ARRAY['Il est mis fin aux fonctions de Mme Amélie de MONTCHALIN, ministre de l''action et des comptes publics.', 'M. David AMIEL est nommé ministre de l''action et des comptes publics.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000053586369', 'HRUX2605723D', '2026-02-26', '2026-02-27', 'Décret du 26 février 2026 relatif à la composition du Gouvernement', ARRAY['Il est mis fin aux fonctions de :
Mme Rachida DATI, ministre de la culture ;
Mme Charlotte PARMENTIER-LECOCQ, ministre déléguée auprès de la ministre de la santé, des familles, de l''autonomie et des personnes handicapées, chargée de l''autonomie et des personnes handicapées.', 'Mme Catherine PÉGARD est nommée ministre de la culture.', 'Mme Maud BREGEON est nommée ministre déléguée, porte-parole du Gouvernement auprès du Premier ministre, et ministre déléguée, chargée de l''énergie auprès du ministre de l''économie, des finances et de la souveraineté industrielle, énergétique et numérique et participe au conseil des ministres.', 'Sont nommés ministres délégués et participent au conseil des ministres pour les affaires relevant de leurs attributions :
- auprès du ministre de l''intérieur :
M. Jean-Didier BERGER ;
Mme Marie-Pierre VEDRENNE, chargée de la citoyenneté ;
- auprès du ministre du travail et des solidarités et du ministre de l''éducation nationale :
Mme Sabrina ROUBACHE, chargée de l''enseignement et de la formation professionnels et de l''apprentissage ;
- auprès de la ministre de la santé, des familles, de l''autonomie et des personnes handicapées :
Mme Camille GALLIARD-MINIER, chargée de l''autonomie et des personnes handicapées.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000053700401', 'PRMX2606463D', '2026-03-18', '2026-03-19', 'Décret n° 2026-184 du 18 mars 2026 relatif aux attributions de la ministre déléguée, porte-parole du Gouvernement auprès du Premier ministre, chargée de l''énergie auprès du ministre de l''économie, des finances et de la souveraineté industrielle, énergétique et numérique', '{}'),
    ('JORFTEXT000053700436', 'INTX2606467D', '2026-03-18', '2026-03-19', 'Décret n° 2026-185 du 18 mars 2026 relatif aux attributions de la ministre déléguée auprès du ministre de l''intérieur, chargée de la citoyenneté', '{}'),
    ('JORFTEXT000053700445', 'INTX2606471D', '2026-03-18', '2026-03-19', 'Décret n° 2026-186 du 18 mars 2026 relatif aux attributions du ministre délégué auprès du ministre de l''intérieur', '{}'),
    ('JORFTEXT000053700510', 'TRSX2606470D', '2026-03-18', '2026-03-19', 'Décret n° 2026-187 du 18 mars 2026 relatif aux attributions de la ministre déléguée auprès du ministre du travail et des solidarités et du ministre de l''éducation nationale, chargée de l''enseignement et de la formation professionnels et de l''apprentissage', '{}'),
    ('JORFTEXT000053700673', 'SFHX2606465D', '2026-03-18', '2026-03-19', 'Décret n° 2026-192 du 18 mars 2026 relatif aux attributions de la ministre déléguée auprès de la ministre de la santé, des familles, de l''autonomie et des personnes handicapées, chargée de l''autonomie et des personnes handicapées', '{}'),
    ('JORFTEXT000054883000', 'HRUX2624937D', '2026-09-22', '2026-09-23', 'Décret du 22 septembre 2026 relatif à la composition du Gouvernement', ARRAY['Il est mis fin aux fonctions de M. Michel FOURNIER, ministre délégué auprès de la ministre de l''aménagement du territoire et de la décentralisation, chargé de la ruralité.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000055070176', 'HRUX2629898D', '2026-11-07', '2026-11-08', 'Décret du 7 novembre 2026 relatif à la composition du Gouvernement', ARRAY['M. Arnaud VIALA est nommé ministre délégué auprès de la ministre de l''aménagement du territoire et de la décentralisation, chargé de la ruralité.', 'Le présent décret sera publié au Journal officiel de la République française.']::TEXT[]),
    ('JORFTEXT000055118391', 'ATDX2630587D', '2026-11-20', '2026-11-21', 'Décret n° 2026-1070 du 20 novembre 2026 relatif aux attributions du ministre délégué auprès de la ministre de l''aménagement du territoire et de la décentralisation, chargé de la ruralité', '{}');

INSERT INTO government_decree_archives (name) VALUES ('JORF_20261223-095133.tar.gz');
