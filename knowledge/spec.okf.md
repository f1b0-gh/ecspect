---
okf_version: "0.2"
id: ecspect/spec
title: Catalogue de normalisation et contrats de télémétrie
status: draft
sources:
  - {id: ecs, title: "Elastic Common Schema 9.5.0", note: "référence épinglée dans le dépôt"}
  - {id: ocsf, title: "OCSF 1.9.0", note: "corpus épinglé de correspondance"}
---

# Finalité

ECSpect relie ce que les sources peuvent émettre, ce que les détections exigent
et les objectifs auxquels elles contribuent. Il doit rendre explicables les
détections qui ne peuvent pas fonctionner dans un périmètre et une fenêtre
donnés : source absente, champ non normalisé, information insuffisante ou besoin
non satisfait. Une définition de catalogue, à elle seule, ne prouve pas qu’une
source fournit effectivement cette information.

Les sorties attendues sont la validation des invariants, la conformité des
données aux contrats de source et des signaux de couverture par objectif.
La pondération appartient au consommateur : aucun score de couverture unique
ne remplace ces signaux. Une absence de données suffisantes doit rester
distinguée d’une conformité démontrée.

Ce document décrit la cible et les responsabilités. Il ne certifie pas que
toutes les capacités sont livrées. L’[état de qualification](https://github.com/f1b0-gh/ecspect/blob/ea3f4cc4acb93616be027683831f0cb27cfbf06a/migration/ocsf-1.10.0/mapping-verification.json)
et le [plan de finalisation](https://github.com/f1b0-gh/ecspect/blob/bc6a414944e62d6c52a208bb98efb38a8f526b0b/upgradeplan.md) recensent les
preuves et les travaux ouverts, séparément des exigences ci-dessous.

## Autorités

Les règles exécutables et les vocabulaires ne sont pas recopiés dans cette
spécification. Une modification d’un invariant exige la revue de son code,
de ses tests et de sa documentation.

| Sujet | Autorité dans ce dépôt |
| --- | --- |
| Définitions, sélections, bindings, politiques et vocabulaires | [Catalogue Nickel](../catalogue/manifest.ncl) et modules référencés |
| Référence ECS et autorisation des extensions | [Référence épinglée](../reference/ecs/9.5.0.ncl), [politique compilée](../crates/ecspect-core/reference/compatibility-policy.ncl) et [contrôles Rust](../crates/ecspect-core/src/compatibility.rs) |
| Contrat et résolution des datasets | [Modèle et contrôles natifs](../crates/ecspect-core/src/dataset.rs) |
| Contraintes des événements et relations | [Plans de validation](../crates/ecspect-core/src/validation.rs) et tests maintenus dans les crates |
| Référence OCSF et correspondances | [Corpus épinglé](../reference/ocsf/1.9.0.ncl), [registre Nickel](../correspondences/) et [audit Rust](../crates/ecspect-core/src/crosswalk.rs) |
| Observables et associations | [Déclarations Nickel](../catalogue/observables/) et [modèle Rust](../crates/ecspect-core/src/observables.rs) |
| Invariants et dépendances | [Contrats d’invariants](invariants.okf.md), [périmètre de dépendances](dependencies.md), manifests et verrous |

## Catalogue et conformité

Nickel est l’unique source maintenue du catalogue. YAML et JSON Schema sont des
sorties optionnelles, dérivées et identifiées ; ils ne doivent pas devenir des
entrées obligatoires du SDK. JSON demeure un format de données, de protocole
et de reçu.

La livraison de production est un profil minimal distinct du paquet d’édition.
Elle contient les définitions natives nécessaires, les contraintes, les bindings,
les observables et les références/politiques requises par la validation ECS.
Les correspondances OCSF, corpus documentaires complets, audits, site et exports
YAML/JSON Schema restent dans l’outillage de conception et de diagnostic ; ils
ne sont pas des dépendances obligatoires du validateur de production. Ils restent
maintenus et vérifiés dans le projet. Une conversion OCSF qui utilise ces
correspondances requiert une préparation et une qualification explicites.

Un profil réduit doit avoir une identité propre, des contrats admis pour cette
identité et les mêmes décisions de validation sur son périmètre déclaré.
Une réduction supplémentaire par dataset doit conserver toute la fermeture des
dépendances ; retirer des fichiers non rencontrés par un seul exemple ne suffit
pas. Les tailles du catalogue livré, du binaire et des caches de construction
sont mesurées séparément.

Le SDK Rust prépare des plans réutilisables depuis les définitions sélectionnées
et vérifie obligatoirement leur compatibilité ECS ainsi que les événements.
Une extension apporte un concept absent d’ECS ; elle ne redéfinit pas un champ
natif et ne peut pas s’autoriser elle-même en modifiant la référence. Les placements
dérivés d’ECS expressément autorisés par la politique compilée restent des
extensions ECSpect, avec origine `ecs_reuse`, types et propriétaires contrôlés ;
voir [I2/I5](invariants.okf.md#i2i5--placement-dérivé-decs-autorisé). Un mapping
accepté par une destination ne remplace pas la validation applicative.

La représentation canonique des événements est le JSON imbriqué. L’adaptation
des clés plates ou mixtes est une fonction explicite de compatibilité, guidée
par le catalogue, avec refus des ambiguïtés. Le brut et les nombres exacts
doivent être conservés ; les clés de données opaques et les éléments distincts
des tableaux ne doivent pas être fusionnés.

Les packages custom restent identifiables par leur provenance et leur version.
Le remplacement d’un champ custom par un champ natif doit pouvoir être déclaré,
audité puis migré avec un rapport des conversions, refus et pertes. Une
dépréciation ne vaut pas autorisation de supprimer des données ou des
descripteurs encore référencés.

## Correspondances et qualité de normalisation

La cible porte sur le corpus OCSF épinglé dans le
[périmètre retenu](ocsf-scope.okf.md) : toute la catégorie Unmanned Systems et
ses objets exclusifs, ainsi que tout le domaine natif `aviation`, sont hors
périmètre sur instruction utilisateur. Les
objets partagés génériques restent inclus ; les cinq membres propres à l'aviation
de `location` sont explicitement exclus selon cette même politique. La référence
complète et les exclusions restent inventoriées explicitement. ECSpect peut conserver des concepts supplémentaires. L’inventaire, les liens
structurels, les conversions sémantiques et la conformité des résultats sont
des axes de preuve distincts, avec leurs propres périmètres et dénominateurs.
Un nom voisin, une cible résolue ou un stockage opaque ne prouvent pas une
conversion sémantique complète.

Les correspondances détaillées préservent propriétaire, rôle, occurrence,
cardinalité, unité, domaine de valeurs, conditions et transformations. Les
branches non couvertes, ambiguïtés et pertes restent visibles. Les exports CSV
sont dérivés de ces correspondances, avec leur provenance ; ils ne sont pas une
seconde source d’édition.

La consultation conserve le sens des champs : définition, contraintes, contexte,
alternatives et référence d’origine. Une projection sensible doit être justifiée
par les faits disponibles. Les faits extraits, champs cibles justifiés,
classification reconnue et ambiguïtés restantes restent distingués ; une classe
inconnue ne doit pas faire disparaître une action explicite.

Le catalogue peut aider un humain à construire des exemples de résultats
normalisés. La génération d’une normalisation depuis des paires brut → résultat
attendu reste une piste différée ; elle ne conditionne pas la livraison actuelle
et ne vaut pas preuve de qualité sans tests indépendants.

## Observables, publication et consommation

Un observable simple représente une valeur recherchable dans son contexte.
Un composite relie plusieurs valeurs qui appartiennent à la même occurrence.
Les composites ne se limitent pas aux couples IP/port. L’extraction, le stockage
et la recherche historique doivent préserver ces associations, sans produit
cartésien entre des éléments de tableaux ou des propriétaires différents.

Le modèle partagé alimente Elastic, Parquet/Iceberg et Antalya, avec ClickHouse
parmi les consommateurs à qualifier. Les représentations analytiques doivent
éviter la duplication systématique du catalogue tout en gardant les mappings,
descripteurs et preuves nécessaires à la relecture et à l’évolution.

L’admission d’un événement, sa publication confirmée et sa relecture sont des
étapes distinctes. Une erreur partielle ou un accusé perdu ne doit pas devenir
une réussite supposée ; les reprises doivent distinguer entrée invalide et
erreur transitoire, et éviter un second append silencieux. Les consommateurs
pipeline et detect doivent conserver ces garanties et leurs identités de source.

Le site Astrok expose les champs, les correspondances et les observables simples
et composites depuis les mêmes données dérivées que le SDK. Les descriptions,
conditions et niveaux de preuve doivent rester consultables. Une page présente
ou un résultat de recherche ne certifie pas une conversion.

L’interface charge le strict nécessaire pour la vue et l’action demandées.
L’ouverture du site ne doit pas télécharger ni développer le catalogue complet.
La recherche, les fiches, les détails de correspondance et les téléchargements
ont des chargements distincts, déclenchés selon le besoin. Cette optimisation
ne doit pas masquer des résultats ou supprimer descriptions, contraintes,
conditions, provenance et observables. Les mesures distinguent octets transférés,
contenu décompressé, taille du DOM et mémoire du navigateur ; la taille de
l’archive du validateur ne constitue pas un budget de l’interface.


## Livraison

Le nouveau build, le SDK et le site doivent être reproductibles sans l’ancien
ECSpect ni un arbre expérimental implicite. Les dépendances externes ont une
acquisition explicite et versionnée. La validation finale couvre aussi les
consommateurs, les destinations, la CI, les avis de sécurité et les chemins de
livraison ; une compilation locale ne clôture pas ces exigences.

Les sources maintenues, entrées irremplaçables, manifests, verrous et recettes
restent conservés. Le nettoyage porte sur les artefacts régénérables et inactifs
après vérification des conditions de rétention. L’ancien dépôt reste disponible
jusqu’à une bascule qualifiée avec possibilité de retour arrière.
