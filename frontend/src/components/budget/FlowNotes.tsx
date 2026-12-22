import type { BudgetBook, FlowModel } from '../../lib/budgetFlow'
import { sum } from '../../lib/budgetFlow'
import { exact } from '../../lib/flowFormat'
import type { BudgetExerciseDto } from '../../types/budget'
import { Icon } from '../icons'

interface Props {
  book: BudgetBook
  exercise: BudgetExerciseDto
  model: FlowModel
  url: string
}

function AccountLimits({ book }: { book: BudgetBook }) {
  return (
    <details className="flow-limits">
      <summary>Comptes de commerce et d’opérations monétaires</summary>
      <p>
        L’état E fixe des plafonds de découvert, distincts des dépenses. Seul le solde de chaque
        famille de comptes contribue à l’équilibre de l’État. Les soldes sont arrondis au million d’euros.
      </p>
      {(['commerce', 'monetary'] as const).map(kind => (
        <div key={kind}>
          <h4>{kind === 'commerce' ? 'Commerce' : 'Opérations monétaires'} · solde de {millions(book.balances[kind])}</h4>
          <dl className="flow-figures">
            {book.overdrafts[kind].map(row => (
              <div key={row.code}>
                <dt>{row.code} · {row.label}</dt>
                <dd>{exact(row.euros ?? 0)}</dd>
              </div>
            ))}
          </dl>
        </div>
      ))}
    </details>
  )
}

function millions(n: number) {
  return n.toLocaleString('fr-FR', { signDisplay: 'exceptZero' }) + ' M€'
}

export function FlowNotes({ book, exercise, model, url }: Props) {
  const { law, source, general_budget: bg } = exercise
  const general = model.code === 'BG'
  const { spending, funds, gap, receipts, levies, account } = model
  const { balances, year } = book
  return (
    <details className="flow-notes">
      <summary>
        <span><Icon name="info" className="size-5" /> Sources, périmètre et calculs</span>
        <Icon name="down" className="size-5" />
      </summary>
      <div>
        <h3>Que représente le graphique ?</h3>
        <p>
          La loi de finances initiale pour {year} prévoit des recettes et autorise des dépenses.
          Les crédits de paiement indiquent ce qui peut être payé pendant l’année.
          Les dépenses réellement exécutées peuvent différer. Le budget de l’État exclut les budgets
          propres des collectivités territoriales et de la Sécurité sociale.
        </p>
        {general && (
          <>
            <h3>Du brut au net, en euros sur l’année</h3>
            <dl className="flow-figures">
              <div><dt>Recettes fiscales nettes</dt><dd>{exact(book.taxTotal)}</dd></div>
              <div><dt>Recettes non fiscales</dt><dd>{exact(sum(book.other))}</dd></div>
              <div><dt>Prélèvements pour les collectivités et l’Union européenne</dt><dd>{exact(-levies)}</dd></div>
              <div><dt>Recettes après prélèvements</dt><dd>{exact(receipts - levies)}</dd></div>
              <div><dt>Crédits bruts du budget général</dt><dd>{exact(bg.cp_euros)}</dd></div>
              <div><dt>Remboursements d’impôts d’État (programme 200)</dt><dd>{exact(spending - bg.cp_euros)}</dd></div>
              <div><dt>Dépenses nettes</dt><dd>{exact(spending)}</dd></div>
              <div><dt>Solde du budget général</dt><dd>{exact(-gap)}</dd></div>
            </dl>
            <p>
              Les impôts sont déjà nets des remboursements d’impôts d’État. L’article {law.credits_article - 1} déduit
              aussi le programme 200 des dépenses brutes. Les remboursements d’impôts locaux (programme 201)
              restent dans les dépenses. Le déficit indique le besoin de financement budgétaire.
              Les intérêts de la dette figurent dans les dépenses. Le remboursement du capital
              relève des opérations de trésorerie.
            </p>
            <p>
              Pour montrer les versements aux collectivités et à l’Union européenne, les flux partent des
              recettes avant prélèvements. Ces prélèvements apparaissent une seule fois à droite, à côté
              des dépenses nettes. Le montant annuel à répartir atteint ainsi {exact(model.total)}.
            </p>
            <h3>Comment lire les 1 000 € ?</h3>
            <p>
              À gauche, chaque impôt est rapporté aux {exact(book.taxTotal)} de recettes fiscales nettes.
              À droite, chaque dépense ou transfert est rapporté aux {exact(model.total)} à répartir.
              Les deux côtés valent chacun 1 000 €. Il s’agit d’une répartition proportionnelle.
              Les recettes du budget général financent en principe l’ensemble des dépenses.
            </p>
            <p>
              Les centimes restants vont aux postes dont la fraction de centime est la plus élevée à chaque
              niveau. Changer de regroupement peut donc déplacer quelques centimes.
              Un très petit montant peut s’afficher à moins de 0,01 €. Les rubans conservent les
              proportions des montants annuels. Le tableau donne les montants détaillés de chaque colonne.
            </p>
            {year === 2025 && (
              <p>En 2025, l’état A présente des écarts de 1 € entre certaines sommes et les totaux publiés
                pour les rubriques 14 et 17 et les recettes fiscales. Les valeurs publiées sont conservées.</p>
            )}
          </>
        )}
        {account && (
          <dl className="flow-figures">
            <div><dt>Recettes annuelles</dt><dd>{exact(receipts)}</dd></div>
            <div><dt>Crédits de paiement</dt><dd>{exact(spending)}</dd></div>
            <div><dt>Solde</dt><dd>{exact(-gap)}</dd></div>
          </dl>
        )}
        {funds > 0 && (
          <p>
            Les fonds de concours et attributions de produits sont évalués à {exact(funds)} en recettes
            et autant en charges. {general
              ? 'Ces crédits affectés sont présentés séparément dans le sélecteur de budget, avec leur ventilation par mission (état F).'
              : account ? 'Ces estimations s’ajoutent aux deux côtés du budget annexe sans modifier le solde.' :
                'Ces estimations ne sont pas incluses dans les flux du budget général.'}
          </p>
        )}
        <h3>L’ensemble de l’État</h3>
        <p>
          Le sélecteur donne aussi accès aux deux budgets annexes, aux six comptes d’affectation spéciale
          et aux six comptes de concours financiers. Des transferts entre ces budgets empêchent
          d’additionner directement leurs dépenses. Le solde du budget général est de {millions(balances.general)}.
          Le solde de l’État, tous budgets et comptes compris, est de {millions(balances.state)}.
        </p>
        <AccountLimits book={book} />
        <h3>Vérifier les chiffres</h3>
        <p>
          Les recettes proviennent de l’état A, les crédits des états B à D et du fichier détaillé de
          la direction du Budget. Les postes sans montant publié restent distincts des zéros.
          Les rubans entre un programme et une catégorie correspondent aux crédits communs aux deux.
        </p>
        <div className="flow-sources">
          <a className="link" href={law.legifrance_url} target="_blank" rel="noreferrer">
            Loi n° {law.number} · article {law.credits_article - 1} et états A à F
          </a>
          <a className="link" href={source.url} target="_blank" rel="noreferrer">Crédits détaillés · XLS</a>
          <a className="link" href={url} download={'flux-etat-' + year + '.json'}>Données du graphique · JSON</a>
        </div>
      </div>
    </details>
  )
}
