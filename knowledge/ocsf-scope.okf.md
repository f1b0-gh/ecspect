---
okf_version: "0.2"
id: ecspect/ocsf-scope
title: Périmètre OCSF de la livraison
status: accepted
---

# Décision utilisateur

Toute la catégorie OCSF **Unmanned Systems** est hors périmètre. Cette décision
remplace l'exigence antérieure d'une correspondance sans exclusion de catégorie.
Elle ne constitue pas une nouvelle correspondance ni une réussite de validation.

Pour la référence épinglée OCSF 1.9.0, cela exclut :

- `drone_flights_activity` — UID 8001 ;
- `airborne_broadcast_activity` — UID 8002 ;
- les objets utilisés exclusivement par ces classes : `aircraft`,
  `unmanned_aerial_system`, `unmanned_system_operating_area`.

L'exclusivité se calcule par parcours transitif des références `object_type`
depuis toutes les classes, avec gestion des cycles. Un objet également atteint
par une classe incluse reste inclus. Un objet sans propriétaire démontré n'est
pas exclu par défaut. Le nom seul ne suffit pas à décider du périmètre.

# Domaine natif aviation

Sur instruction utilisateur du 2026-11-27, **tout le domaine natif `aviation`**
est également hors périmètre, qu'il concerne des aéronefs habités ou non.
La politique compilée refuse ce domaine. Les deux événements et les trois objets
d'extension aviation sont retirés des deux manifestes actifs, ainsi que la
composition aviation du record `unclassified`. Les sources Nickel non
sélectionnées et les preuves historiques sont conservées, sans promesse de support.
Les tests de support spécifiques deviennent historiques ; les contrôles génériques
(points géographiques, nombres exacts, données source épinglées) restent testés.
Cela ne retire aucun objet partagé du corpus OCSF et ne crédite aucune conversion.

# Champs aviation dans un objet partagé

L'objet OCSF `location` reste inclus. Cinq de ses attributs sont toutefois hors
périmètre, sur la base de leur définition épinglée : `aerial_height`,
`geodetic_altitude`, `geodetic_vertical_accuracy`, `horizontal_accuracy` et
`pressure_altitude`. Ils décrivent les UAS, les aéronefs ou les mesures ADS-B.
Cette exclusion porte sur leurs identifiants canoniques exacts, dans tous leurs
contextes, y compris WHOIS ; elle ne s'étend pas à un champ homonyme d'un autre
objet. Les coordonnées, descriptions, geohash, fournisseur et autres données
locales génériques restent dans le périmètre. Le corpus source complet est conservé.

La vue CSV dérivée applique ces cinq exclusions et distingue leur motif de celui
des classes et objets exclusifs. Les diagnostics bruts d'une conversion peuvent
encore les signaler comme non convertis : cela n'en fait pas un travail requis.
L'intégration uniforme de cette distinction aux diagnostics natifs et à l'UI
reste à qualifier.

# Conséquences

Arrêter les développements et la qualification spécifiques à cette catégorie.
La cible de complétude porte sur le reste du corpus. Les objets et champs
partagés génériques, la conformité ECS, les observables et les autres critères du plan
restent requis. La référence OCSF complète et les preuves déjà produites restent
conservées ; on ne retire pas de source ou de test actif pour améliorer un score.

Les rapports doivent distinguer : inventaire complet, éléments hors périmètre,
liens structurels du périmètre retenu et lacunes restantes. Une ligne de mapping
issue d'une classe exclue ne crédite pas un attribut partagé ; il faut qu'une
ligne admissible dans le périmètre retenu reste disponible.

La baseline complète compte 7 904 attributs. La vue retenue en exclut 196
(136 attributs de classe, 55 attributs d'objets exclusifs et 5 attributs aviation
partagés), soit 7 708 attributs. Le rapprochement de cette baseline donne
6 111 attributs liés structurellement et 1 597 lacunes. La vue antérieure à
l'exclusion des cinq champs reste conservée avec ses propres reçus. Aucun gain de conversion n'est attribué à ce changement de scope.
Ces nombres ne certifient pas la sémantique ni une livraison complète.

# Preuves et intégration

`migration/ocsf_scope_view.py` produit une vue CSV compressée sans perte des
colonnes, ainsi qu'une liste explicite des exclusions. Il contrôle la référence
épinglée et la fermeture des objets, filtre aussi les contextes de classes,
puis recalcule les liens à partir des identifiants de mapping de la baseline.
Les entrées, commandes, empreintes et limites de la vue actuelle sont enregistrées
sous `evidence/ocsf-scope/aviation-fields/`. Les sept tests de sélection couvrent
les objets partagés, les cycles, les contextes exclus et les cinq champs aviation,
sans exclusion par simple ressemblance de noms. Il ne modifie ni le CSV historique ni ses reçus.

Cette vue dérivée ne signifie pas que le filtrage est déjà branché sur toute la
CLI. La sélection native des correspondances est maintenant appliquée : les
1 368 déclarations du registre maintenu ont été évaluées avec la CLI, puis les
31 dont `source.class` appartient à la catégorie exclue ont été désélectionnées.
Le registre actif conserve 1 337 entrées ; les déclarations restent présentes.
`evidence/ocsf-scope/registry-selection.json` lie les sources, le manifeste avant
et après, les exclusions exactes et la copie figée du manifeste précédent.
La sélection ne repose pas sur les noms de fichiers ou les identifiants.

L’intégration ATT&CK/tickets a ensuite identifié deux déclarations supplémentaires
`airborne_broadcast_activity.attacks` et `drone_flights_activity.attacks` dans le
candidat historique. Elles ne sont pas enregistrées dans la livraison. Le
registre maintenu comptait 1 374 entrées après ajout de 37 groupes du
périmètre retenu ; 33 groupes historiques sont désélectionnés. Les huit cas
aériens de la fixture ATT&CK sont exclus de la suite maintenue, dont les
126 autres cas/28 groupes gardent leurs attentes. L’ancien candidat et ses
preuves restent inchangés. Voir `evidence/attack-ticket-integration/adoption.json`.

L'intégration native restante concerne l'inventaire, les compteurs, les CSV
complets, le backlog, les filtres de l'UI et la qualification du paquet minimal.
Lors de l'intégration des candidats ATT&CK/tickets ou de toute campagne figée,
conserver les 31 exclusions explicites : ne pas réinstaller leur manifeste
complet par copie. La qualification globale devra porter sur le registre final. Les campagnes globales figées en cours
conservent leur périmètre d'origine et seront rapprochées avec cette décision.
Les classes exclues ne sont plus une condition de clôture de la livraison.

Le groupe WHOIS OSINT porte maintenant le registre à 1 375 entrées, sans
réintroduction aérienne. Le contrôle des deux manifestes natifs conserve
1 178 définitions actives, sans aviation :
`evidence/ocsf-scope/registered-whois-selection.json`. Le groupe WHOIS possède
une qualification ciblée ; cela ne qualifie pas tout le registre.

La composition WHOIS candidate étend ensuite ces groupes aux 85 classes retenues :
le registre maintenu compte **1 464 entrées**, dont 90 déclarations WHOIS.
`evidence/whois-correspondence/class-composition-verification.json` vérifie
l'héritage exact des routes et la préservation des contraintes des 65 cibles.
Cela ne qualifie pas encore toutes les conversions ni leur CSV. Les exclusions
aviation restent inchangées ; ce changement de volume n'est pas un crédit de
couverture sémantique.
