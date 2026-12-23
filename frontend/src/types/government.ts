/** Réponse de `GET /api/gouvernement` (src/api/government_dto.rs). */

export interface GovernmentOfficeDto {
  uid: string
  label: string
  /** Portefeuille, tel que publié. */
  short_label: string
  precedence: number | null
  start: string
  end: string | null
  ongoing: boolean
}

/** Décret publié au Journal officiel, avec son lien Légifrance. */
export interface DecreeDto {
  nor: string
  title: string
  signed_on: string
  published_on: string
  url: string
}

/** Titulaire précédent ou suivant du même portefeuille, dans un autre gouvernement ou non. */
export interface GovernmentHolderDto {
  actor_uid: string
  first_name: string | null
  last_name: string | null
  official_url: string | null
  government_name: string | null
  start: string
  end: string | null
}

export interface GovernmentMemberDto {
  source_uid: string
  actor_uid: string
  first_name: string | null
  last_name: string | null
  /** URL de la fiche à l'Assemblée : présente seulement si la personne a siégé. */
  official_url: string | null
  office: GovernmentOfficeDto
  /** Qualité publiée : « Ministre », « Ministre délégué »… */
  quality: string
  /** La même qualité, accordée : « Ministre déléguée ». */
  label: string
  precedence: number | null
  start: string
  end: string | null
  ongoing: boolean
  publication_date: string | null
  /** Décret de nomination ; `null` si aucun n'est rattaché avec certitude. */
  appointment_decree: DecreeDto | null
  /** Décrets d'attributions de sa fonction, du plus ancien au plus récent. */
  attribution_decrees: DecreeDto[]
  /** Décret qui met fin à la fonction ou la change en cours de gouvernement. */
  end_decree: DecreeDto | null
  predecessor: GovernmentHolderDto | null
  /** Titulaire suivant : celui dont ce mandat est le prédécesseur. */
  successor: GovernmentHolderDto | null
}

export interface GovernmentDto {
  uid: string
  /** Nom court publié, en majuscules : « LECORNU II ». */
  name: string
  start: string
  end: string | null
  ongoing: boolean
  /** Fin des fonctions : précède `end`, le temps des affaires courantes. */
  cessation_decree: DecreeDto | null
  /** Dans l'ordre protocolaire publié. */
  members: GovernmentMemberDto[]
}

export interface GovernmentHistoryResponse {
  /** Du plus récent au plus ancien. */
  governments: GovernmentDto[]
}
