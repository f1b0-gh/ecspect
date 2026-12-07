---
okf_version: "0.2"
id: ecspect-next/invariants
title: Contrats d'invariants du catalogue Nickel natif
status: draft
---

# Invariants du SDK natif

L'autorité exécutable est répartie entre les contrôles de compatibilité, les
plans de validation et les contrats de datasets, avec le vocabulaire ECS et la
politique Nickel embarqués. Le tableau ci-dessous indique les contrôles et tests
maintenus ; leur présence ne remplace pas le résultat de la campagne de
qualification. Les [preuves courantes](https://github.com/f1b0-gh/ecspect/blob/ea3f4cc4acb93616be027683831f0cb27cfbf06a/migration/ocsf-1.10.0/mapping-verification.json) gardent
la distinction entre admission statique, validation d'événements et publication.

## Traçabilité des exigences

| Code | Responsabilité et limite | Code et tests maintenus |
| --- | --- | --- |
| I1 | Espaces d'extension autorisés, segments non vides ; aucune autorisation implicite d'un nouveau namespace. | [Compatibilité](../crates/ecspect-core/src/compatibility.rs), [acceptations et refus](../crates/ecspect-core/tests/compatibility.rs) |
| I2 | Types et réutilisation native ECS ; protection contre les copies de faits natifs selon les scopes de la politique. Une détection lexicale ne prouve pas l'absence de tout doublon sémantique. | [Compatibilité](../crates/ecspect-core/src/compatibility.rs), [copies et bindings custom](../crates/ecspect-core/src/compatibility/custom.rs), [rôles natifs](../crates/ecspect-core/tests/native_roles.rs), [bindings custom](../crates/ecspect-core/tests/custom_bindings.rs) |
| I3 | Conserver les faits et employer leurs champs ECS lorsqu'ils sont applicables. La lecture exacte et les conversions qualifiées ne permettent pas de déduire les faits absents ni de certifier toutes les normalisations. | [Document brut](../crates/ecspect-core/src/raw_document.rs), [tests de nombres et clés](../crates/ecspect-core/tests/raw_document.rs), [conversions par famille](../crates/ecspect-core/tests/conversion.rs) ; preuve sémantique à établir par conversion |
| I4 | Cohérence de la classe, de l'activité et des catégories ECS, sans inventer une classification depuis les autres champs. | [Compatibilité](../crates/ecspect-core/src/compatibility.rs), [événements natifs](../crates/ecspect-core/tests/native_events.rs), [classes sans catégorie](../crates/ecspect-core/tests/uncategorized_events.rs) |
| I5 | Rôles, entités et ancêtres explicites ; les chemins de métadonnées spécialisés gardent leur propriétaire. | [Ancêtres](../crates/ecspect-core/src/compatibility/ownership.rs), [bindings](../crates/ecspect-core/src/compatibility/custom.rs), [localisation](../crates/ecspect-core/tests/custom_location.rs), [associations Discovery](../crates/ecspect-core/tests/custom_discovery.rs) |
| I6 | Une identité de graphe déclarée doit sélectionner un identifiant natif autorisé. Le type et la sélection ne prouvent pas sa stabilité réelle chez le producteur. | [Contrôle des objets](../crates/ecspect-core/src/compatibility.rs), [cas positifs et négatifs](../crates/ecspect-core/tests/compatibility.rs) |
| I7 | Une extension déclarée recherchable par sous-chaîne utilise le type prévu ; aucun retypage d'un champ ECS n'en découle. L'indexation réelle reste une qualification de destination. | [Contrôle des champs](../crates/ecspect-core/src/compatibility.rs), [tests de compatibilité](../crates/ecspect-core/tests/compatibility.rs) |
| D1 | Domaine déclaré d'une classe, appartenant à la politique admise. | [Contrôle des événements](../crates/ecspect-core/src/compatibility.rs), [tests de compatibilité](../crates/ecspect-core/tests/compatibility.rs) |
| C3 | Identités de dataset et sélections explicites sans jokers ; les recherches de contrats sont exactes. | [Admission des datasets](../crates/ecspect-core/src/dataset.rs), [index des contrats](../crates/ecspect-core/src/dataset/contracts.rs), [configurations refusées](../crates/ecspect-sdk-core/tests/dataset.rs), [recherches et provenance](../crates/ecspect-sdk-core/tests/dataset/batch.rs) |

Les mentions générales « I1..I9 » ne définissent pas à elles seules I8 et I9.
Aucune définition de ces deux identifiants n'a été retrouvée dans l'autorité
historique inspectée (`knowledge/invariants.okf.md` et le code/tests du cœur),
ni dans les diagnostics du cœur natif. Ils ne sont donc ni inventés ici ni
comptés comme contrôles validés. L'audit de conservation doit porter sur les
règles et tests effectivement définis, au-delà de cette nomenclature : cette
table ne certifie pas la parité de toutes les fonctions de l'ancien SDK.

## I2 — réutilisation native d'un champ ECS

Une déclaration d'objet qui cite un champ ECS doit référencer un vrai champ de
la référence épinglée et un champ explicitement permis pour son couple entité/rôle.
Une permission voisine ou un champ autorisé dans un autre rôle ne suffit pas.
La politique compilée fait autorité ; un catalogue fourni par un appelant ne peut
pas l'assouplir. Une projection directe vers un champ ECS et sa présence dans une
déclaration d'objet réutilisable sont deux contrôles distincts.

La politique actuelle admet `threat.enrichments.indicator.reference` pour
`matched_indicator/target`, en accord avec le champ ECS existant. Il ne s'agit
pas d'une permission générique sur les descendants ou d'autres rôles. Le test
[matched_reference_owner](../crates/ecspect-core/tests/matched_reference_owner.rs)
couvre cette sélection et les refus de champs/rôles voisins. La présence de ce
binding n'établit pas à elle seule une conversion OSINT complète.

## I2/I5 — placement dérivé d’ECS autorisé

Sur accord utilisateur, deux branches d’extension peuvent réemployer les types
ECS épinglés : `entity.target.ecspect.whois.as.*` depuis `threat.indicator.as.*`
et `entity.target.ecspect.domain_contact.geo.*` depuis `threat.indicator.geo.*`.
Ce sont des **extensions ECSpect**, pas des chemins ECS natifs. Leur propriétaire
reste respectivement WHOIS ou contact ; aucune identité d’hôte ou d’indicateur
n’est inventée pour transporter ces données.

Chaque feuille porte `ecs_reuse`, le chemin source exact. La politique compilée
vérifie le suffixe, le vrai champ ECS (sans multifield ni conteneur implicite),
le type et le vocabulaire. L’objet reste une métadonnée du rôle `target`, sans
ancêtre, identité de graphe ni champs ECS propres. Une provenance absente ou
invalide ne permet pas de contourner les gardes custom. Les autres copies de
concepts ECS restent refusées. Nickel compose les déclarations à partir de la
référence ; Rust vérifie le résultat indépendamment de cette composition.

Contrôle : `compatibility/reuse.rs` ; cas positifs et négatifs : `ecs_reuse`.
L’admission ne prouve ni la sémantique OCSF ni la conversion d’un événement.

## I4 — catégorie et classification événementielles

Une classe ordinaire déclare ses catégories ECS compatibles. Si `event.category`
est fourni, le plan Rust exige un tableau de valeurs ECS ayant une intersection
non vide avec les catégories de la classe. La catégorie n'est pas déduite des
autres champs de l'événement.

Une classe dont le sens ne correspond à aucune catégorie ECS peut déclarer
`uncategorized_reason` : texte non blanc, sans caractères de contrôle et limité à
1 024 octets UTF-8, avec une liste de catégories compatibles vide ou absente.
Cette métadonnée est soumise à l'admission du catalogue de confiance. Une raison
combinée à une catégorie, manquante lorsque la liste est vide, `null`, mal typée
ou hors limites est refusée.

Dans ce cas, la catégorie de l'événement peut être absente ou vide. Les valeurs
éventuellement fournies restent des valeurs ECS, dans un tableau ; leur pertinence
exige une qualification du producteur. La classe et son activité restent contrôlées.
L'exception n'élargit ni le vocabulaire ECS, ni les domaines admis, ni les rôles.

Tests : `uncategorized_events`, `native_events` et `flat_keys`. Contrat, motivation
et reproduction : `migration/event-category-exceptions.md`. Le champ de justification
ne vaut pas correspondance OCSF ni preuve de conversion complète d'une classe.

Le domaine natif `aviation` est hors périmètre et refusé par la politique D1,
y compris pour une classe sans catégorie ECS. Ses événements et extensions
spécifiques ne sont pas sélectionnés dans le catalogue livré. Le test
`aviation_scope` vérifie ce refus et le maintien des huit domaines de sécurité.
La référence OCSF complète reste épinglée ; elle ne vaut pas admission native.

## T1 — point géographique d’extension

Le candidat géographique admet explicitement le type geo_point pour une feuille
d’extension. Le compilateur de contraintes réutilise le même domaine géographique
exact que pour ECS ; il ne transforme pas une chaîne quelconque en coordonnées.
I1 (namespace), I2 (types ECS) et I5 (propriétaire et ancêtres) restent inchangés.
Les points géographiques des domaines retenus restent disponibles ; aucune
position, géométrie de zone ou relation propriétaire n'est inventée.

Tests : `geographic_extension_type`, `geographic_extension_runtime` et
`native_validation`. Les anciens tests UAS/aviation sont conservés comme sources
historiques hors livraison et ignorés par la suite maintenue. Ils ne constituent
plus une condition de clôture.


### Compteurs cumulatifs : placements ECS dérivés exacts

Les compteurs cumulés ne partagent pas les valeurs des compteurs courants.
Six feuilles `event.ecspect.cumulative_traffic_observation.{network,source,destination}.{bytes,packets}`
sont admises avec `ecs_reuse` vers la feuille ECS correspondante, de type `long`.
La politique compilée autorise ces six couples exacts, le propriétaire
`cumulative_traffic_observation` et le rôle `target`, sans élargir les préfixes
WHOIS. Ce sont des extensions ECSpect, pas des champs ECS natifs. Les types,
propriétaires et métadonnées incompatibles sont refusés. L’égalité des valeurs
ne fusionne jamais deux observations et aucune somme ou fenêtre n’est déduite.
Les tests maintenus `cumulative_traffic` couvrent les refus de compatibilité,
les propriétaires, valeurs exactes et dix classes ; `ecs_reuse` reste la
régression des emplacements existants. Le lien structurel ne certifie pas une
équivalence sémantique complète ; les recommandations timespan restent explicites.


### Compteurs proxy : observation distincte et placements ECS exacts

Six feuilles `event.ecspect.proxy_traffic_observation.{network,source,destination}.{bytes,packets}`
réemploient les contrats ECS correspondants de type `long`, dans le propriétaire
`proxy_traffic_observation`, rôle `target`. La politique compilée autorise ces
couples exacts ; ce sont des extensions ECSpect, pas des chemins ECS natifs.
L'absence d'origine ECS, les types et propriétaires incompatibles sont refusés.

Les directions source/destination concernent seulement le segment proxy rapporté.
Aucun pair physique, IP, port, NAT ou initiateur n'est inféré. Les observations
courante, cumulative et proxy restent distinctes, même si leurs valeurs sont
égales. Aucune somme, soustraction ou fenêtre n'est fabriquée. Les recommandations
timespan et les conversions partielles restent explicites dans le CSV.

La cible publique `proxy_traffic` couvre les treize classes, 150 contextes,
les valeurs exactes, les propriétaires, le rejeu et les refus atomiques.
Les cibles `network_traffic`, `cumulative_traffic` et `ecs_reuse` restent maintenues.
Les profils proxy autonomes des classes web ne supposent pas de trafic courant
ou cumulatif absent de leur schéma source. Tunnel conserve ses faits proxy sans
revendiquer la conversion de ses autres compteurs. Le lien structurel ne
certifie pas une équivalence sémantique complète ni une association de pairs.
