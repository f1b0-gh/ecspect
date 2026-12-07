# Exemples indépendants de tickets OCSF

`source.json` est un fragment de conversion OCSF 1.9.0 pour detection_finding,
activité 1. Il contient les huit attributs de ticket, dans les formes scalaire
`ticket` et tableau `tickets`. Les trois valeurs égales désignent trois
occurrences distinctes. Ce fragment n'est pas une qualification d'événement
OCSF complet.

`context.json` contient le contexte natif fourni indépendamment : classification,
date, identité de finding et séquence exacte supérieure à 2^53. Ces valeurs ne
sont pas déduites du fragment source. `expected.json` conserve ce contexte et
ajoute trois records `foreign_record`, leurs références séparées et une valeur
URL partagée sans rôle. Les textes, y compris les répétitions et le texte vide
de status_details, restent inchangés. Aucune propriété ni cible d'action du
ticket n'est déduite.

Le test `crates/ecspect-core/tests/ticket_targets.rs` contrôle l'admission native
de la cible et les refus de références, de rôles, de cardinalités et d'enums
incompatibles. Il ne fait pas encore appel à un convertisseur de tickets. Une
admission structurelle ne prouve ni la conversion, ni la conservation des
occurrences lors de son exécution, ni toutes les classes/activités findings.

Référence consultée : `reference/ocsf/1.9.0.ncl`, membre `objects.ticket`.
L'extraction consultée et le reçu de qualification sont conservés sous
`evidence/ticket-target-admission/`. La correspondance détaillée et les limites
restent décrites dans `migration/ticket-whois-readiness.md`.
