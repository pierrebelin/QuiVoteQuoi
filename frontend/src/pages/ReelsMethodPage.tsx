import { Link } from 'react-router'
import { PageHeader } from '../components/ui'

/**
 * Méthode publique de la publication Instagram du jour (README §2) : le carrousel du
 * scrutin de la veille qui a réuni le plus de votants, et ses stories. La règle est
 * celle qu'applique la chaîne `reels/scripts/prepare.mjs` ; elle n'a pas de paramètre
 * à lire sur l'API. Les posts des programmes, eux, sont préparés à la main par l'éditeur.
 */
const RULES = [
  {
    title: 'Le scrutin retenu',
    text: "Chaque jour, le scrutin public de la veille qui a réuni le plus de votants (pour, contre, abstention). En cas d'égalité, le plus petit numéro de scrutin l'emporte.",
  },
  {
    title: 'Les jours sans vote',
    text: "Un jour sans scrutin public la veille ne produit aucune publication : aucun autre scrutin n'est choisi pour le remplacer.",
  },
  {
    title: 'Ce qui est montré',
    text: "Cinq images : le texte et son intitulé officiel, le résultat et son décompte, la répartition des votes dans l'hémicycle, la position de chaque groupe, puis le lien vers le vote de chaque député sur le site. Les mêmes images paraissent ensuite en stories.",
  },
  {
    title: "D'où viennent les chiffres",
    text: "Tous les chiffres et libellés viennent des données de l'Assemblée nationale, telles que le site les publie ; aucun n'est rédigé à la main. La source et le numéro du scrutin figurent sur chaque image, le lien officiel dans la légende.",
  },
  {
    title: 'Le lundi, ce qui a changé',
    text: "Le lundi à 18 h, un carrousel liste les changements arrivés sur le site la semaine passée : ceux des programmes des candidats s'il y en a, sinon les nouveautés du site. Chaque ligne est le message du journal des modifications du site, repris mot pour mot : ce texte ne vient pas des données de l'Assemblée. Une semaine sans changement ne produit aucune publication.",
  },
  {
    title: "Quand l'Assemblée ne siège pas, les programmes",
    text: "Pendant une suspension des travaux, deux carrousels au plus peuvent montrer ce qui a changé dans les programmes des candidats sur une période affichée : les passages réécrits, avant et depuis, et les extraits ajoutés sur le site. Tous les extraits concernés y sont, cités mot pour mot depuis le site officiel, par ordre alphabétique et sans commentaire. Ceux dont la page source a changé ne sont pas comparés. Le nombre d'extraits ne dit rien d'un programme.",
  },
]

export default function ReelsMethodPage() {
  return (
    <div className="space-y-9">
      <PageHeader
        title="Comment est choisi le scrutin publié chaque jour ?"
        lede="Un carrousel paraît chaque jour sur Instagram à 18 h, suivi des mêmes images en stories. Cette page décrit la règle appliquée."
      />

      <div className="grid gap-x-14 gap-y-9 lg:grid-cols-2">
        {RULES.map((rule) => (
          <section key={rule.title} className="border-t border-line pt-5">
            <h3 className="heading-5 text-ink">{rule.title}</h3>
            <p className="mt-2 text-[15px] leading-[1.55] text-ink-soft">{rule.text}</p>
          </section>
        ))}
      </div>

      <p className="text-[15px] text-ink-soft">
        <Link to="/semaine" className="link">
          Voir la semaine de votes
        </Link>
      </p>
    </div>
  )
}
