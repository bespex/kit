# be spex: gemeinsame Farbthemen und Tray-Symbole

Konzept, Stand 2026-11-25. Teil I: Farbthemen. Teil II: Tray-Symbole.

# Teil I: Farbthemen und Stile

Beschrieben in [`ROADMAP.md`](../ROADMAP.md) (Farbthemen K1, Stile K2, Prüfung K3, Auswahl je App K4,
Umstellung der Apps K5). Entschieden am 2026-11-25: Farbthema und Stil sind getrennt wählbar, jede App
speichert ihre Wahl selbst (keine App-übergreifende Wahl), gemeinsames Repo `bespex/kit` mit getrennten
Artefakten.

# Teil II: Tray-Symbole

Gilt für die Apps mit Tray-Symbol: **Tasqlet**, **CodeDeck**, **Maillet**. PocketTray bleibt bewusst
anders: Es ist ein Panel-Applet mit symbolischen Icons.

## 8. Regeln (Stil A „Farbkachel“, entschieden 2026-11-25)

- **Kachel:** abgerundetes Quadrat über die ganze Fläche (Radius ≈ 22 % der Kantenlänge), gefüllt in der
  Farbe der App. Darauf ein helles Piktogramm als Linie, Strichstärke ≈ 1/11 der Kante, runde Enden.
- **Eine Farbe je App**, deutlich verschieden im Farbkreis:

  | App | Kachel | Piktogramm |
  |---|---|---|
  | Tasqlet | Rostrot `#b4410e` | Quadrat mit Haken |
  | Maillet | Petrol `#0f7f73` (statt Violett, das zu nah an CodeDecks Indigo lag; bestätigt 2026-11-25) | Umschlag mit M |
  | CodeDeck | **Ausnahme:** dunkle Kachel mit Verlauf | Stapel: Orange oben, darunter zwei Indigo-Stufen |

- **CodeDeck** behält sein dunkles Symbol. Damit es sich auch auf dunklen Panels abhebt, ohne farbig oder
  grau zu werden, hat es seit 2026-11-25 zwei Dinge:
  - einen weiter gespreizten Verlauf, `#3f454d` oben links bis `#121417` unten rechts;
  - eine feine Lichtkante, Weiß mit 38 % oben links bis 5 % unten rechts.

  Quellen sind `public/codedeck.svg` und für 16 und 24 px `src-tauri/icons/codeck-small.svg`.
- **Zustandsmarken** sind in allen Apps gleich, Formen und Größen wie in Maillet (CodeDeck `icon.rs`
  `mark_waiting`, Tasqlet `tray.rs`):
  - eine weiße Pille mit dunkler Zahl oben rechts (Anzahl);
  - ein Punkt unten rechts für den Zustand, grün „läuft/fertig“, Bernstein „fragt/wartet“;
  - beide mit dunklem Ring, damit sie auf jeder Kachel stehen.
- **Kleine Größen:** Für 16 und 24 px gibt es eine eigene vereinfachte Vorlage, ohne Schein und Konturen,
  mit dickeren Formen.
- Muster aller Vorschläge: `Tasqlet/.scratch/tray-vorschlaege/` (`index.html`, `codedeck3.html`).

## 9. Umsetzung

| App | Stand |
|---|---|
| CodeDeck | neue Kachel umgesetzt und mit 0.4.10 veröffentlicht (2026-11-25) |
| Tasqlet | entspricht den Regeln; Abgleich der Marken mit Maillets Maßen steht in `Tasqlet/TODO.md` |
| Maillet | umgesetzt 2026-11-25: `src-tauri/icons/icon.svg` (Petrol-Kachel, Umschlag mit M als Linie, Maße wie Tasqlet), PNGs 32/128/256/512, `dist/icon.png`, Kopie in `bespex.github.io/public/icons/maillet.svg`; erscheint mit dem nächsten Release |
