# Farbthemen: Namen aus der Natur, jedes mit eigenem Platz

Konzept, Stand 2026-12-09. Freigegeben und umgesetzt am 2026-12-09 (`ROADMAP.md` K8); die Werte stehen in
`themes/colors/`.

## 1. Namen

Heute folgen die Namen keinem Muster (Material, Landschaft, Himmelskörper, Eigenschaft, Werkzeug). Neu: **ein Wort
aus der Natur** (Landschaft, Pflanze, Gestein, Himmelserscheinung), mit eindeutigem, freundlichem Bild, das auf
Deutsch und Englisch dasselbe meint. Länder und Regionen nicht (Politik, Klischees), Wetter und Stimmungen nicht
(kippen leicht ins Negative, lassen sich Farben schlecht zuordnen).

Die Ids der bleibenden Themen ändern sich nicht, nur `name.de`/`name.en`.

**Acht statt elf** (Nutzer, 2026-12-09): drei helle, fünf dunkle; mit „Automatisch“ ein Raster 3 × 3. Die drei
hellen müssen deutlich verschieden und alle gut nutzbar sein; vor allem muss jedes der fünf dunklen einen eigenen
Grund haben, es zu wählen.

| Id | heute | neu (de / en) | |
|---|---|---|---|
| `paper` | Papier | Düne / Dune | bleibt |
| `ink` | Tinte | Klippe / Cliff | nimmt Frost auf |
| `colorful` | Bunt | Kirschblüte / Blossom | bleibt |
| `graphite` | Graphit | Vulkan / Volcano | bleibt |
| `fjord` | Fjord | Fjord / Fjord | bleibt |
| `forest` | Wald | Wald / Forest | bleibt |
| `moon` | Mond | Mond / Moon | bleibt |
| `elegance` | Eleganz | Bernstein / Amber | bleibt |
| `frost` | Frost | – | entfällt (zweites kühles Hell neben Klippe) |
| `studio` | Studio | – | entfällt (drittes Gold; „weniger Kontrast“ leistet die Stilachse) |
| `terminal` | Terminal | – | entfällt (Nische, ohne Mono nur halb; kann mit „Achse Schrift“ zurückkommen) |

Kein Abbilden der entfallenen Ids: Es gibt wenige Installationen, eine unbekannte Id fällt auf das Standardthema
zurück. Das Entfernen ist trotzdem ein Bruch im Sinn des Kits (neue Hauptversion).

## 2. Befund der Farben

Gemessen als Abstand in OKLab (×100; unter etwa 10 wirkt es gleich), Bilder aller Themen im Projektfenster von
CodeDeck.

- **Die hellen Themen sind gut getrennt:** warm (Papier), kühl (Frost), schlicht weiß (Tinte), farbig (Bunt).
- **Die dunklen nicht.** Sechs von sieben haben einen fast unbunten, fast gleich hellen Grund (Chroma 1, Abstand der
  Gründe untereinander 1 bis 5); nur Fjord ist bläulich. Unterschieden werden sie fast nur über den Akzent, und der
  fällt in zwei Gruppen:
  - Gold: Mond `#e9c46a`, Eleganz `#d4af6a`, Studio `#cdb68a`; Abstand untereinander **4 bis 7**.
  - Orange: Graphit `#f26500`, Wald `#f99549`; Abstand **10**, Grund von Wald und Eleganz Abstand **1**.
- **Akzent zu nah an Statusfarben:** Studio (zu Warnung 9, zu OK 8), Eleganz (11 / 9), Mond (zu Warnung 10),
  Papier (zu Warnung 10). Ein Knopf im Akzent liest sich dort leicht als „Achtung“ oder „gut“.

## 3. Jedem Thema sein Platz

Jedes Thema bekommt eine Rolle, die kein anderes hat; die Farben folgen der Rolle und dem Namen. Werte sind
Richtungen, die genauen Farben setzt erst die Umsetzung mit `npm run check` (Kontrast, Abstände).

**Hell**

| Thema | Rolle | Nachjustieren |
|---|---|---|
| Düne | warm, zum Lesen | weniger gesättigt: Elfenbein (`#f8f5ef`), Flächen Sand, Dateiliste heller (zwischen Deck und Sitzungen, `#f2ede5`); Akzent Karamell (`#9e6233`); Warnung Olivgelb, OK Blaugrün, damit die drei auseinanderbleiben |
| Klippe | kühl, klar, höchster Kontrast | Kreideweiß und Meeresblau; vom Frost das Eisblau der Flächen, damit es nicht nüchtern-grau wirkt |
| Kirschblüte | freundlich, frisch, farbig | siehe unten |

**Kirschblüte** (Vorlagen des Nutzers: Kirschblüten am Zweig, Kirschen, Apfelblüte). Freundlich und farbig, aber
nicht rosa-lastig. Gewählt (Nutzer, 2026-12-09, vorläufig): **Bordeaux als Akzent**.

- Grund helles Creme (`#fcfbf7`), Flächen warmes Weiß, nicht grün und nicht rosa.
- Akzent Kirsche/Bordeaux (`#8e1630`): so dunkel wirkt ein Hauptknopf wie Wein, nicht wie „Achtung“. Gefahr weicht
  nach Zinnober aus (`#e0461e`), OK ist Blattgrün (`#3f7a12`), die KI Violett (`#6a4fb0`).
- Bereiche: Himmel (Bereich 1), Blütenstaub-Gelb in den Köpfen, Blattgrün hell in der Sitzungsspalte, Blütenrosa in
  der Projektleiste. Vorsicht: CodeDeck färbt mit den Bereichen seine größten Flächen; eine Farbe dort prägt das
  ganze Fenster (der erste Entwurf wirkte darum zu grün).
- Verworfen: Akzent Blattgrün mit Creme-Grund (freundlich, aber weniger Kirsche).

**Dunkel**: jedes mit eigenem Grund zum Wählen.

| Thema | Wofür man es wählt | Nachjustieren |
|---|---|---|
| Vulkan | Standard: neutral, nichts färbt die Inhalte, Markenorange | bleibt: das eine neutrale Grau |
| Fjord | ruhig und kühl, blaue Stunde | bleibt; KI-Farbe etwas violetter (Abstand zum Akzent heute 9) |
| Wald | grün und weich für die Augen, lange Sitzungen | siehe unten |
| Mond | am dunkelsten: Nacht, dunkler Raum, OLED, wenig Blendung | Grund dunkler und bläulich (Helligkeit 19 → 15, Ton ~260); Akzent blasses Mondlicht (Creme, Chroma ≤ 8) statt Gold |
| Bernstein | warm, abends, wenig Blau | Grund fast schwarz (`#0d0a07`); von links nach rechts dunkler: Projektleiste Honig, Sitzungen warmes Braun, Dateien Dunkelbraun, Deck fast schwarz; Akzent Honig (`#e8a33c`); Warnfarbe roter |

**Wald** (Vorlagen des Nutzers: Laubwald mit Sonnenstrahlen im Herbst, Nadelwald mit braunem Gras). Das erste Bild
trägt das Thema, aus dem zweiten kommen Moosgrün und Braun für die Reihen; sein Blau gehört zu Fjord.

- Grund fast schwarzes Waldgrün (etwa `#141a12`), Flächen dunkles Oliv, Linien Moos.
- Schrift hell mit einem Hauch Sonnenlicht (blasses Gelbgrün, etwa `#e6e8c8` aufgehellt).
- Akzent: **Sonnenstrahl**, helles Gelbgrün (etwa `#d4dc7a`). Kein anderes Thema hat ihn, und Wald stößt sich so
  nicht mit Bernstein (beide sonst warm-orange). OK weicht nach Moos-/Blaugrün aus (etwa `#3a9060` aufgehellt).
- Herbstlaub: Ocker (`#d8902e`) als Warnung, Rostbraun (`#8a3e14`) in Reihen und Bereichen; Gefahr bleibt Rot.
- Andere Möglichkeit: Akzent Ocker. Dann liegt er nahe an Bernstein, der Unterschied läge nur im Grund.

Danach hat jedes dunkle Thema eine eigene Grundfarbe (neutral, blau, grün, blauschwarz, braunschwarz) und einen
eigenen Akzent (Orange, Hellblau, Sonnen-Gelbgrün, Mondcreme, Honig).

## 4. Offene Fragen

1. Wald: Akzent Sonnenstrahl (Vorschlag) oder Ocker?
2. Projektleiste: gefällt nicht in jedem Thema; vermutlich eine Frage der Abgrenzung (Stilachsen), nicht der Farbe.

## 5. Umfang

`themes/colors/*.json` (Namen, Farben; `frost`, `studio`, `terminal` löschen), `npm run build` und `npm run check`,
Galerie prüfen. Neue Hauptversion des Kits. In den Apps: Auswahl als Raster 3 × 3, Verweise auf die entfallenen Ids
entfernen (CodeDeck `LEGACY` in `src/theme.ts`).

## 6. Zweite Runde (2026-12-18)

Entworfen in Daylet (eigene Themen Sonne und Venus), dann für alle Apps übernommen (Nutzer, 2026-12-18). Ziel:
deutlich verschiedene Themen mit guter Ergonomie. Leitlinien aus Studien und Gestaltungsregeln (Apple HIG,
Material, NN/g, APCA): hell liest sich am Tag meist besser, darum drei solide helle Themen; dunkel ist stärker
Geschmackssache, darum fünf. Dunkle Gründe nicht schwarz, Schrift nicht reinweiß und nicht zu hart (APCA bis etwa
Lc −86 statt −92 bis −100), Akzente auf dunklem Grund entsättigt, höhere Ebenen heller.

| Id | de / en | Rolle |
|---|---|---|
| `sonne` | Sonne / Sun | neu, ersetzt Düne: warmes Creme, Sonnenorange, Knöpfe Karamell; „Automatisch“ hell |
| `colorful` | Kirschblüte / Blossom | unverändert |
| `ink` | Klippe / Cliff | überarbeitet: Nebelgrau statt Kreideweiß, Petrol statt Kobalt, Schrift 13:1 statt 17:1 |
| `venus` | Venus / Venus | neu, ersetzt Bernstein: warmes Neutraldunkel, Gold; „Automatisch“ dunkel |
| `moon` | Mond / Moon | Schrift etwas weicher |
| `forest` | Wald / Forest | Flächen halb so grün, Schrift neutral, Akzent Birkenrinde-Amber statt Limette |
| `graphite` | Schiefer / Slate | ersetzt Vulkan (Id bleibt): neutrales Grau ohne Blaustich, Türkis |
| `dusk` | Dämmerung / Dusk | neu, ersetzt Fjord (zu blau): gedämpftes Aubergine, Immergrün-Blau |

Entfallen ohne Abbilden: `paper`, `elegance`, `fjord`; eine gespeicherte Wahl fällt auf „Automatisch“ zurück.
Verworfen: Salbei (helles Grüngrau mit Moosgrün; schön, aber neben Klippe und Wald entbehrlich).
