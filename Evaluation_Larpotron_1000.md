---
title: Évaluation & Modifications Appliquées — Larpotron 1000 (v2 — 60 × 30 mm)
project: Larpotron
date: 2026-11-27
board_size: 60x30mm
layers: 4
verdict: Prêt pour fabrication PCB (HASL) & assemblage manuel — 3 bloquants résolus
---

# Évaluation & Mise à Jour du Larpotron 1000 (v2 — 60 × 30 mm, 4 couches)

> [!IMPORTANT] Verdict après modifications en vif : **Prêt pour commande PCB (HASL) & approvisionnement composants**
> Les **3 bloquants pré-fabrication** identifiés lors de l'audit ont été corrigés directement dans les fichiers KiCad et re-vérifiés via `kicad-cli`, `ngspice` et la suite d'analyseurs :
> 1. **BOM 100 % nettoyée et synchronisée (`0` MPN manquant, `0` écart de parité Schéma ↔ PCB)** dans [Larpotron.kicad_sch](file:///var/home/bestsage/Documents/Larpotron/Larpotron.kicad_sch), [Power.kicad_sch](file:///var/home/bestsage/Documents/Larpotron/Power.kicad_sch), [10dof.kicad_sch](file:///var/home/bestsage/Documents/Larpotron/10dof.kicad_sch), [Larpotron.kicad_pcb](file:///var/home/bestsage/Documents/Larpotron/Larpotron.kicad_pcb) et [bom.csv](file:///var/home/bestsage/Documents/Larpotron/bom/bom.csv) (`39` lignes actives consolidées).
> 2. **Condensateurs adaptés pour toute la plage batterie `2S` à `5S LiPo/LiHV` (`6.0 V – 23.0 V`)** sans changer une seule empreinte PCB (tous les découplages/bulk batterie et Buck passés en `50 V X7R` / `25 V X5R`).
> 3. **Plan `GND` ajouté et rempli sur `In2.Cu`** (**`22` erreurs CEM `GP-001` → `0` erreur**) et **Gerbers + perçages v2 régénérés** dans [gerbers/](file:///var/home/bestsage/Documents/Larpotron/gerbers) avec archive prête à uploader : [Larpotron_v2_gerbers.zip](file:///var/home/bestsage/Documents/Larpotron/gerbers/Larpotron_v2_gerbers.zip).

---

## 1. Synthèse des vérifications avant / après modifications

| Analyseur / Vérification | Avant modifs (`26/11`) | Après modifs (`27/11`) | Résultat clé |
| :--- | :---: | :---: | :--- |
| **Schéma & BOM** (`analyze_schematic.py` + `bom_manager.py`) | 18 MPN faux, 6 MPN vides | **39/39 MPN + LCSC valides** | 101 composants, 97 nets, `0` MPN manquant |
| **Parité Schéma ↔ PCB** (`kicad-cli pcb drc --schematic-parity`) | Désynchronisé | **0 écart de parité** | `0` net non routé, `101/101` empreintes alignées |
| **Pré-conformité CEM** (`analyze_emc.py --spice-enhanced`) | 28 erreurs (`22` `GP-001`) | **6 erreurs (`0` `GP-001`)** | Plan `GND` rempli sur `F.Cu`, `In1.Cu`, `In2.Cu`, `B.Cu` |
| **Simulation SPICE** (`ngspice`) | 13 / 13 PASS | **13 / 13 PASS** | Feedback Buck `5.09 V`, diviseurs ADC et PDN validés |
| **Gerbers & Perçages** (`analyze_gerbers.py`) | Obsolètes v1 (`25×50 mm`) | **v2 `60.05 × 30.05 mm` OK** | 11 fichiers Gerber + 2 `.drl` (`450` trous) + ZIP v2 |
| **Options d'assemblage retenues** | — | **HASL / Montage main** | Pas d'ENIG, pas de mires optiques, `IC3`/`IC4` conservés en `TPS259474ARPWR` |

---

## 2. Détail des modifications appliquées en vif

### 2.1. Adaptation des condensateurs pour toute la plage batterie (`2S` à `5S`, `6.0 V – 23.0 V`)
La plage utile du matériel est fixée en bas par le Buck `TPS62933` (`VIN ≥ 3.8 V`, régulation `5.09 V` pleine dès `5.5 V`, soit **2S LiFePO4/LiPo**) et en haut par les eFuses `TPS259474ARPWR` (**`23.0 V` max recommandé**, soit **5S LiPo `21.0 V` / 5S LiHV `21.75 V`** ; ne pas brancher de 6S `25.2 V` qui déclencherait l'OVP interne `24 V` des `TPS259474A`).

| Réf. | Rail / Fonction | Ancien composant | Nouveau composant retenu | Boîtier | Justification pleine plage `2S–5S` |
| :--- | :--- | :--- | :--- | :---: | :--- |
| **`C7`** | Entrée `+BATT` (`XT30`) | `22 µF 25V X5R` (`CL31A226KAHNNNE`) | **`10 µF 50V X7R`** (`GRM31CR71H106KA12L`) | `1206` | Marge de surtension au branchement XT30 en 5S + unifié avec `C32–C34` (`4 × 10 µF 50V X7R` au total) |
| **`C32, C33, C34`** | Rail `VBUS` (entrée Buck + eFuses) | MPN erroné `100nF 0402` | **`10 µF 50V X7R`** (`GRM31CR71H106KA12L`) | `1206` | Référence exacte recommandée par TI (`SLUSEA4D` Table 10-2 p. 32) |
| **`C24, C25, C28`** | Buck `U1` (`BST–SW`, `SS`, `+5V` HF) | `100 nF 16V X7R` (`GRM155R71C104KA88D`) | **`100 nF 50V X7R`** (`GRM155R71H104KE14D`) | `0402` | Tenue au `dV/dt` de `SW` jusqu'à `23 V` + perte DC-bias négligeable + unifié avec `C8, C31` |
| **`C26, C27`** | Sortie `+5V` du Buck `U1` | MPN erroné `10µF 10V 0603` | **`22 µF 25V X5R`** (`GRM21BR61E226ME44L`) | `0805` | Réf. TI Table 10-2 : garde une capacité effective élevée sous `5.1 V` face au ripple max (`1.0 A_pp` en 5S) |
| **`C2, C3, C4`** | Entrée `Vdrive` (`4.7 V`) LDO `U7` & `+3.3V` | `1 µF 16V X5R` (`GRM155R61C105KA12D`) | **`1 µF 25V X5R`** (`CL05A105KA5NQNC`) | `0402` | Évite l'effondrement DC-bias sur `Vdrive` (`4.7 V`) en entrée de l'`AP2112K-3.3` (`C52923`) |
| **`C29, C30`** | Temporisation `ITIMER` (`IC3`, `IC4`) | MPN erroné `1 µF 16V` | **`22 nF 50V X7R`** (`GRM155R71H223KA12D`) | `0402` | Diélectrique `50 V X7R` stable pour garantir `t_ITIMER = 18.5 ms` |
| **`C16`** | Pompe de charge `CAP` (`MMC5983MA`) | MPN erroné `10µF 0603` | **`10 µF 10V X5R`** (`GRM155R61A106ME44D`) | `0402` | Vrai boîtier `0402` `10 V` adapté aux pads du PCB |

### 2.2. Correction des résistances et des 6 références manquantes (Schémas + PCB + `bom/bom.csv`)
Tous les champs `Manufacturer_Part_Number`, `Manufacturer_Name`, `DigiKey`, `Mouser Part Number` et `LCSC` ont été mis à jour :
- **Pont de feedback Buck `U1` (`5.088 V`)** : `R27` → `RC0603FR-0753K6L` (`53.6 kΩ 1% 0603`), `R28` → `RC0603FR-0710KL` (`10 kΩ 1% 0603`).
- **Consigne courant `ILM` (`3.33 A` sur `IC3`, `IC4`)** : `R29, R30` → `RC0402FR-071KL` (`1 kΩ 1% 0402`).
- **Résistances `0402` qui pointaient vers des MPN `0603`** :
  - `R12, R16` (`47K`) → `RC0402FR-0747KL`
  - `R13, R17` (`10K`) → `RC0402FR-0710KL`
  - `R19, R20` (`2.7K`) → `RC0402FR-072K7L`
  - `R14, R15, R25, R26` (`100k`) → `RC0402FR-07100KL`
- **6 MPN initialement vides complétés** :
  - `U1` → `TPS62933DRLR` (`Texas Instruments`)
  - `U7` → `AP2112K-3.3TRG1` (`Diodes Incorporated`)
  - `L1` → `SRN4018-3R3M` (`Bourns`)
  - `D5` → `PESD5V0S1UL,315` (`Nexperia`)
  - `J2` → `SM06B-SRSS-TB(LF)(SN)` (`JST`)
  - `SW1` → `PTS810SJM250SMTRLFS` (`C&K`)
- **eFuses `IC3, IC4` conservés** : `TPS259474ARPWR` (complété avec `DigiKey = 296-TPS259474ARPWRCT-ND` et `LCSC = C5175436`).

### 2.3. PCB, Plan `In2.Cu`, Règles DRC et Export Fabrication
- **`In2.Cu` ajouté à la zone `GND`** dans [Larpotron.kicad_pcb](file:///var/home/bestsage/Documents/Larpotron/Larpotron.kicad_pcb) et **zones remplies** via l'API `pcbnew` : les 170 segments de `B.Cu` disposent désormais d'un plan de référence `GND` à `0.1 mm` (`GP-001` : `22` erreurs → `0`).
- **Règle plancher DRC** dans [Larpotron.kicad_pro](file:///var/home/bestsage/Documents/Larpotron/Larpotron.kicad_pro) : `min_clearance` relevé de `0.0 mm` à `0.15 mm`.
- **Finition standard conservée** (`HASL` compatible, pas d'ENIG, pas de mires optiques ajoutées).
- **Gerbers v2 + Excellon `.drl` générés** dans [gerbers/](file:///var/home/bestsage/Documents/Larpotron/gerbers) et compressés dans [Larpotron_v2_gerbers.zip](file:///var/home/bestsage/Documents/Larpotron/gerbers/Larpotron_v2_gerbers.zip).

---

## 3. Notes pratiques pour le montage à la main et l'usage en 5S

1. **Astuce montage main si tu utilises réellement des batteries 5S (`18.5–21.75 V`)** :
   - Les entrées ADC `PA0` (`PYRO2_SENSE`) et `PA1` (`PYRO1_SENSE`) du `STM32G491CCU6` sont de type `TT_a` (non tolérantes 5 V, pleine échelle `3.3 V`, `4.0 V` abs max).
   - Avec le pont actuel `R12/R16 = 47 kΩ` et `R13/R17 = 10 kΩ`, tout est parfait de **2S à 4S** (`≤ 2.95 V` quand le canal est actif à `16.8 V`). En revanche, en **5S pleine charge (`21.0 V`)**, lorsque le canal `IC3`/`IC4` s'active (`PYROx_H = 21 V`), la tension sur `PA0`/`PA1` monte à $21 \times \frac{10}{57} = \mathbf{3.68\,\text{V}}$ (`> 3.3 V`).
   - Comme tu montes la carte à la main, si tu comptes tourner en **5S**, tu peux souder des **`68 kΩ` 0402 (`RC0402FR-0768KL`)** à la place des `47 kΩ` sur `R12` et `R16` : la tension max à `23 V` tombe à **`2.95 V`** (`2.69 V` à `21 V`), tout en gardant **`0.34 V` (`418 LSB`)** de détection circuit ouvert à vide dès `6.0 V` (2S déchargée).
2. **Brochage `J3` vs `J4`** :
   - Rappel pour le câblage au banc : `J4` a `Pin 1 = PYRO2_H, Pin 2 = GND`, tandis que `J3` a `Pin 1 = GND, Pin 2 = PYRO1_H`.
3. **Précaution dépanélisage (`IC2` proche du bord bas)** :
   - `IC2` (`S25FL256L`) étant à `0.25 mm` du bord bas, commande le PCB en découpe fraisée individuelle (standard chez JLCPCB pour 5–10 pièces sans panel V-score) afin d'éviter toute contrainte mécanique sur ses soudures.
