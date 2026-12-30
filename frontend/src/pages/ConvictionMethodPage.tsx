import { ReportLink } from '../components/convictions/Convictions'
import { PageHeader } from '../components/ui'

/** Méthode publique du registre des condamnations (README §8.4). */
const RULES = [
  {
    title: 'Les personnes couvertes',
    text: 'Les députés de la législature, les membres du Gouvernement et les candidatures déclarées pour 2027.',
  },
  {
    title: 'Des condamnations définitives seulement',
    text: "Seules les condamnations pénales définitives figurent au registre : ni enquête, ni mise en examen, ni décision frappée d'appel ou de pourvoi.",
  },
  {
    title: 'La règle de comptage',
    text: 'Le nombre affiché sur une fiche est celui de ses entrées : une entrée par décision, même quand elle retient plusieurs infractions.',
  },
  {
    title: 'Les sources admises',
    text: "Une source officielle qui nomme la personne : Conseil constitutionnel, Journal officiel, communiqué d'une juridiction ou d'un parquet. Ni la presse ni Wikipédia ne suffisent.",
  },
  {
    title: 'La relecture',
    text: "Chaque entrée est relue avant publication : la relecture confirme que la condamnation est définitive, que les sources nomment la personne et qu'il s'agit bien d'elle.",
  },
  {
    title: 'La revérification',
    text: 'Chaque entrée est revérifiée au moins une fois par semaine. Sa date de dernière vérification est affichée.',
  },
  {
    title: 'Les motifs de retrait',
    text: 'Une entrée est retirée en cas de réhabilitation, d’amnistie, d’annulation, d’erreur, de source devenue indisponible ou quand la personne sort du champ du registre.',
  },
  {
    title: 'Un registre incomplet',
    text: "Le registre ne contient que ce qu'une source officielle publie. Les personnes sans identifiant Wikidata vérifié n'y figurent pas. L'absence d'entrée n'est pas un casier vierge.",
  },
]

export default function ConvictionMethodPage() {
  return (
    <div className="space-y-9">
      <PageHeader
        title="Que contient le registre des condamnations ?"
        lede="Le registre recense des condamnations pénales définitives, avec leur source officielle. Cette page décrit les règles appliquées."
      />

      <div className="grid gap-x-14 gap-y-9 lg:grid-cols-2">
        {RULES.map((rule) => (
          <section key={rule.title} className="border-t border-line pt-5">
            <h3 className="heading-5 text-ink">{rule.title}</h3>
            <p className="mt-2 text-[15px] leading-[1.55] text-ink-soft">{rule.text}</p>
          </section>
        ))}
        <section className="border-t border-line pt-5">
          <h3 className="heading-5 text-ink">Signaler une erreur</h3>
          <p className="mt-2 text-[15px] leading-[1.55] text-ink-soft">
            <ReportLink />
          </p>
        </section>
      </div>
    </div>
  )
}
