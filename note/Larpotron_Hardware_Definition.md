---
title: Larpotron — Définition Matérielle (Hardware Definition)
aliases:
  - Larpotron HDD
  - Larpotron 1000
project: Larpotron
version: v2 (Larpotron 1000)
date: 2026-11-27
board_size: 60x30mm
layers: 4
ecosystem:
  - Larpotron
  - LoRatron
tags:
  - larpotron
  - hardware-definition
  - avionique
  - documentation
---

# Larpotron — Définition Matérielle

> [!abstract] En une phrase : c'est quoi la Larpotron ?
> La **Larpotron** (version *Larpotron 1000*) est un **calculateur de vol et centrale d'acquisition miniature (60 × 30 mm)** tout-en-un : elle mesure les mouvements et l'altitude en temps réel, enregistre les données en boîte noire, surveille et distribue l'énergie de la batterie, pilote deux canaux d'allumage pyrotechniques sécurisés, et sert de base d'alimentation et de communication à sa carte radio compagne (**LoRatron**).

---

## 1. Rôle général : à quoi elle sert ?

La carte est pensée pour être le **cerveau embarqué** d'un engin autonome soumis à de fortes contraintes dynamiques (fusée expérimentale, projectile instrumenté / *Patator*, banc mobile ou drone) :

1. **Comprendre ce qui se passe en vol** grâce à une centrale de capteurs complète à 10 degrés de liberté (accélération, rotation, pression/altitude, boussole, température).
2. **Ne rien perdre des données** en enregistrant tout à haute fréquence dans une mémoire « boîte noire » dédiée, récupérable ensuite par USB-C.
3. **Agir au bon moment** (éjection de parachute, séparation d'étage, déclenchement d'actionneur) via **2 sorties pyrotechniques protégées** avec vérification préalable de continuité des inflammateurs.
4. **Alimenter et piloter tout l'écosystème embarqué** à partir d'une seule batterie LiPo, notamment la carte radio longue portée **LoRatron** empilée juste au-dessus ou des modules externes (GPS, capteurs additionnels, bus CAN).

---

## 2. Vue d'ensemble de l'architecture

```mermaid
flowchart TB
    subgraph ALIM["Alimentation & Energie"]
        BATT["Batterie 2S a 5S (XT30)"] --> MES["Mesure Tension & Courant"]
        MES --> BUCK["Convertisseur 5V (forte puissance)"]
        USB["Port USB-C (PC / Bureau)"] --> AIG["Aiguillage auto Batterie / USB"]
        BUCK --> AIG
        AIG --> LDO["Regulateur 3.3V (faible bruit)"]
    end

    subgraph COEUR["Coeur de Calcul & Memoire"]
        MCU["Microcontroleur Principal (STM32)"]
        FLASH["Memoire Boite Noire (32 Mo)"]
        IHM["Bouton BOOT & LED de statut"]
        MCU <--> FLASH
        IHM <--> MCU
    end

    subgraph CAPTEURS["Centrale 10-DOF (Mouvement & Altitude)"]
        IMU["Accelerometre + Gyroscope 6 axes"]
        BARO["Barometre / Altimetre"]
        MAG["Boussole 3 axes (Magnetometre)"]
    end

    subgraph PYRO["Actionnement Pyrotechnique"]
        PY1["Sortie Pyro 1 (protegee + test continuite)"]
        PY2["Sortie Pyro 2 (protegee + test continuite)"]
    end

    subgraph EXT["Ports Externes & Empilement (LoRatron)"]
        PORTS5V["Ports SPI / UART / I2C (+5V fourni)"]
        CAN["Port Bus CAN (+3.3V fourni)"]
        DBG["Port Debug (ST-Link) & USB-C"]
    end

    MES --> PY1
    MES --> PY2
    BUCK --> PORTS5V
    LDO --> MCU
    LDO --> CAPTEURS
    LDO --> FLASH
    LDO --> CAN

    MCU <--> CAPTEURS
    MCU <--> MES
    MCU --> PY1
    MCU --> PY2
    MCU <--> PORTS5V
    MCU <--> CAN
    MCU <--> DBG
```

---

## 3. Les briques fonctionnelles en détail

### 3.1. Le cerveau de calcul (Microcontrôleur)
* **C'est quoi :** Un microcontrôleur 32 bits rapide (**STM32G491**, cœur ARM Cortex-M4 jusqu'à **170 MHz**) équipé d'unités d'accélération mathématique matérielles, de **512 Ko** de mémoire programme et de **112 Ko** de mémoire vive.
* **Ça fait quoi :** Il exécute tout le logiciel embarqué en temps réel : lecture rapide des capteurs, calculs de filtrage et d'estimation d'orientation/altitude, détection des phases de vol (décollage, apogée, atterrissage), prise de décision pour les tirs pyrotechniques, écriture dans la boîte noire et dialogue avec les autres cartes.
* **Particularité :** Il fonctionne sur son oscillateur interne haute précision, **sans quartz mécanique externe**, ce qui le rend insensible aux vibrations intenses et aux chocs au départ ou à l'impact.

---

### 3.2. La centrale de capteurs « 10-DOF » (Mouvement, Orientation & Altitude)
Trois capteurs complémentaires sont regroupés sur un bus rapide dédié et isolés à une extrémité de la carte, loin des sources de chaleur et de courant fort :

| Capteur | C'est quoi ? | Ça fait quoi concrètement ? |
| :--- | :--- | :--- |
| **Centrale inertielle 6 axes** *(ICM-45686)* | Accéléromètre 3 axes (jusqu'à **±32 g**) + Gyroscope 3 axes (jusqu'à **±4000 °/s**) | Mesure les fortes accélérations de poussée/choc et les vitesses de rotation très rapides (vrille/roulis) sans saturer. Une horloge de synchronisation et un signal d'alerte dédiés garantissent des mesures datées à la microseconde près. |
| **Baromètre de précision** *(BMP581)* | Capteur de pression atmosphérique et de température | Mesure l'altitude par rapport au sol et la vitesse verticale (montée / descente), indispensable pour détecter l'apogée. |
| **Magnétomètre 3 axes** *(MMC5983MA)* | Boussole numérique 3D haute sensibilité | Mesure le champ magnétique terrestre pour connaître l'orientation absolue (cap) et corriger la dérive naturelle du gyroscope sur la durée. |

---

### 3.3. La mémoire « Boîte Noire » (32 Mo)
* **C'est quoi :** Une puce de mémoire Flash non-volatile dédiée de **32 Mo** (256 Mbit, *S25FL256L*), branchée sur son propre canal de communication indépendant de celui des capteurs.
* **Ça fait quoi :** Elle enregistre en continu toutes les mesures brutes et événements du vol à haute cadence sans jamais ralentir la lecture des capteurs. Les données restent intactes même si la batterie est débranchée ou arrachée à l'atterrissage, et peuvent être relues tranquillement sur ordinateur via le port USB-C.

---

### 3.4. Alimentation intelligente & Surveillance batterie

> [!info] Double source d'alimentation automatique (Batterie sur le terrain / USB-C au bureau)
> Tu peux brancher la carte sur un ordinateur en **USB-C** sans batterie pour développer, configurer ou vider la boîte noire : l'électronique logique et les capteurs s'alimentent automatiquement par l'USB sans envoyer de courant vers la prise batterie ni activer l'étage de puissance. Dès qu'une batterie est branchée, elle prend le relais proprement.

* **Entrée Batterie (prise XT30 horizontale) :** Accepte directement une batterie LiPo, LiHV ou LiFePO4 de **2S à 5S** (plage d'utilisation de **6 V à 23 V**).
  > [!warning] Limite batterie : 5S maximum
  > Ne pas brancher de batterie **6S** (~25,2 V) : les sécurités internes de surtension se déclenchent autour de 24 V pour protéger la carte.
* **Génération 5 V forte puissance (~5,1 V / jusqu'à 3 A) :** Un convertisseur à découpage abaisse la tension de la batterie avec un très haut rendement (sans chauffer) pour fournir du **5 V** aux connecteurs externes et alimenter directement une carte radio gourmande comme le **LoRatron**.
* **Génération 3,3 V faible bruit (jusqu'à 600 mA) :** Un second régulateur linéaire « propre » filtre l'alimentation pour fournir un **3,3 V** ultra-stable au microcontrôleur, à la boîte noire, au bus CAN et aux capteurs de précision.
* **Compteur d'énergie batterie intégré (*INA226*) :** La carte mesure en permanence et avec grande précision :
  * la **tension exacte** de la batterie (vérification de charge avant le tir, alerte batterie faible) ;
  * le **courant total consommé** en temps réel (électronique + cartes externes + impulsions pyro) ;
  * la **puissance et l'énergie** tirées sur l'accu.

---

### 3.5. Double canal pyrotechnique sécurisé (`PY1` & `PY2`)
* **C'est quoi :** Deux sorties de puissance indépendantes sur petits connecteurs 2 broches verrouillables, pilotées chacune par un **fusible électronique intelligent (eFuse)** plutôt que par un simple transistor classique.
* **Ça fait quoi :**
  1. **Mise à feu d'inflammateurs ou d'actionneurs** (parachutes principal/secours, séparation, largage) directement avec l'énergie de la batterie.
  2. **Protection active anti-court-circuit (survie du calculateur) :** En pyrotechnie, un inflammateur qui brûle se met souvent en court-circuit franc. Ici, chaque canal **plafonne automatiquement le courant à ~3,3 A** et coupe proprement après **~18,5 ms** de surcharge ou en cas de surchauffe. Résultat : la batterie ne s'effondre pas et **le calculateur de vol ne redémarre jamais au moment du tir**.
  3. **Sécurité au démarrage :** Les deux sorties sont maintenues matériellement éteintes par défaut tant que le logiciel ne commande pas volontairement l'activation.
  4. **Test de continuité intégré :** Même quand les sorties sont éteintes, un courant minuscule et totalement inoffensif sonde chaque ligne. Le microcontrôleur lit la tension de retour pour savoir **avant le lancement** si l'inflammateur est bien connecté, coupé ou absent, et **pendant le tir** si l'impulsion a bien été délivrée.

---

## 4. Connectique, Ports d'extension & Contrôles

Tous les connecteurs externes (hors batterie et USB-C) utilisent le standard miniature **JST-SH** (pas de 1 mm) placé sur les bords de la carte pour faciliter le câblage dans un tube étroit ou l'interconnexion avec le **LoRatron**.

### 4.1. Tableau des connecteurs de la carte

| Port / Marquage | Type de prise | Alimentation présente | Rôle & Utilisation typique |
| :--- | :--- | :--- | :--- |
| **Batterie (`+` / `-`)** | XT30 horizontal | Entrée **6 V – 23 V** (2S–5S) | Alimentation principale de puissance (vol / banc). |
| **USB-C** | USB-C horizontal | Entrée **5 V** (depuis PC) | Récupération des logs boîte noire, configuration, télémétrie USB, mise à jour firmware sans sonde, alimentation de bureau (protégé contre l'électricité statique). |
| **`PY1` & `PY2`** | 2× JST-SH (2 broches) | Sortie batterie commutée (~3,3 A max) | Branchement des 2 inflammateurs pyrotechniques ou petits actionneurs de puissance. *(Attention au sens des fils entre PY1 et PY2 lors du câblage).* |
| **`SPI2`** | JST-SH (6 broches) | Sortie **+5 V** fournie | Bus haut débit principal + alimentation 5 V, taillé pour relier et alimenter la carte radio **LoRatron**. |
| **UART (`T3` / `R3`)** | JST-SH (4 broches) | Sortie **+5 V** fournie | Port série + alimentation 5 V, idéal pour brancher un **module GPS** externe ou un périphérique série. |
| **`I2C1`** | JST-SH (4 broches) | Sortie **+5 V** fournie | Bus pour ajouter facilement de petits capteurs externes, un écran de contrôle au sol ou des accessoires. |
| **`CAN`** | JST-SH (4 broches) | Sortie **+3,3 V** fournie | **Bus CAN** robuste (jusqu'à 500 kbps) pour chaîner plusieurs cartes électroniques dans une fusée ou un banc d'essai sur une simple paire de fils torsadés. |
| **`DEBUG`** | JST-SH (6 broches) | Accès **+3,3 V** | Branchement d'une sonde de développement (**ST-Link**) : programmation, contrôle du Reset matériel et trace haut débit en direct. |

### 4.2. Contrôles directs & Pastilles cachées sous la carte
* **Bouton `BOOT` :** Permet, en le maintenant appuyé au branchement de l'USB-C, de forcer la carte en mode mise à jour logicielle directe depuis n'importe quel PC (sans aucun programmateur externe).
* **LED jaune de statut :** Voyant lumineux piloté par le microcontrôleur pour donner un diagnostic visuel immédiat sur le pas de tir (initialisation, état de la continuité des pyros, prêt au vol, erreur).
* **Pastilles d'extension au dos de la carte :** Deux liaisons série supplémentaires (`T1`/`R1` et `T2`/`R2`) ainsi que des pastilles d'alimentation (`+5V`, `+3.3V` et masse `G`) sont accessibles sous la carte si un projet demande de souder des fils supplémentaires.

---

## 5. Format mécanique & Intégration physique

* **Format compact standardisé :** **60 × 30 mm** aux coins arrondis, conçu pour rentrer facilement dans des cellules/tubes de faible diamètre.
* **Empilement direct (*Stacking*) :** **4 trous de fixation M2.5** aux quatre coins (entraxe **55 × 25 mm**), exactement alignés sur ceux du **LoRatron** pour monter les deux cartes l'une sur l'autre avec 4 entretoises.
* **Composants sur une seule face :** 100 % des composants sont montés sur le **dessus** de la carte ; le dessous est entièrement plat (uniquement des pastilles plates de test/soudure), ce qui simplifie l'assemblage, évite d'arracher des pièces lors des manipulations et permet de plaquer la carte contre un support isolant.
* **Découpage physique en 3 zones propres :**
  1. **Extrémité Puissance & Pyro :** arrivée batterie, conversion 5 V, mesure courant et sorties d'allumage regroupés d'un côté.
  2. **Centre Logique :** microcontrôleur, mémoire boîte noire, USB-C, debug et ports de communication.
  3. **Extrémité Capteurs (10-DOF) :** accéléromètre/gyroscope, baromètre et boussole isolés à l'opposé de la batterie et des forts courants pour garantir des mesures propres (notamment pour la boussole magnétique).

---

## 6. Fiche récapitulative express

| Caractéristique | Spécification |
| :--- | :--- |
| **Dimensions / Fixation** | **60 × 30 mm** (4 couches) — 4 trous **M2.5** (entraxe 55 × 25 mm) |
| **Alimentation batterie** | **2S à 5S** LiPo / LiHV / LiFePO4 (**6 V à 23 V** via prise XT30) |
| **Alimentation bureau** | **USB-C** (5 V, bascule automatique sans batterie) |
| **Alimentation fournie aux extensions** | **5 V** (jusqu'à 3 A partagés, pour LoRatron / GPS / accessoires) et **3,3 V** |
| **Calculateur** | Microcontrôleur 32 bits **170 MHz** (512 Ko Flash, 112 Ko RAM, sans quartz externe) |
| **Capteurs embarqués (10-DOF)** | IMU 6 axes (**±32 g**, **±4000 °/s**) + Baromètre/Altimètre + Boussole 3 axes + Température |
| **Télémétrie énergie** | Mesure temps réel Tension batterie + Courant total + Puissance |
| **Stockage embarqué** | **32 Mo** de mémoire Flash « Boîte Noire » dédiée |
| **Sorties de puissance** | **2 canaux Pyro** protégés (limitation ~3,3 A, anti-court-circuit) + **test de continuité** |
| **Communications externes** | **USB-C**, **CAN**, **SPI**, **I2C**, **1× UART** sur prise (+ **2× UART** sur pastilles au dos), **Debug SWD** |
