# IDEAS

<!-- Entwürfe. Nicht ohne ausdrückliche Freigabe umsetzen. -->

## Achse Schrift
Achse **Schrift** (System · Rund · Mono) als achte Stilachse; damit könnte ein Thema wie das 2026-12-09 entfernte Terminal zurückkommen, das ohne Mono nur halb wirkte.

## Akzent der App
Eine Einstellung ersetzt den Akzent des Themas durch die Markenfarbe der App (CodeDeck-Orange, Maillet-Petrol, Tasqlet-Rostrot). Die Prüfung müsste diese Paare mittesten.

## Eigene Themen der Nutzer
Eigene Themen als Datei im Konfig-Ordner der App, geprüft mit `check`, mit Hinweis abgelehnt, wenn sie die Prüfung verfehlen (Tasqlet 2.6 wartet darauf). Dafür bräuchte `apply` einen Weg für Themen außerhalb von `sx.css` (Variablen aus `themeDecls` direkt aufs Element).

## Bessere Reihenfarben
Die abgeleiteten Reihenfarben (`seriesTones`, aus CodeDeck) liefern bei manchen Themen zwei fast gleiche Farben (Salbei: Abstand 1,3); Salbei und Sepia setzten sie deshalb fest. Für eigene Themen verbessern.

## Zweites Verlaufsende auf dem Hauptknopf
CodeDeck verlor mit dem Umstieg das zweite Ende des Verlaufs auf dem Hauptknopf (`accent-fill-2`); dafür bräuchte das Kit `reach`.

## Exakte Bereichsflächen je Thema
CodeDecks `zoneSurfaces` ins Kit holen, falls das Mischen bei der Umstellung von CodeDeck nicht reicht.

## Rust-Crate mit den Theme-Dateien
Ein Rust-Crate mit denselben Theme-JSON-Dateien, erst wenn etwas außerhalb der Oberfläche Themen braucht.

## Glossar in der CI abgleichen
Die CI gleicht `docs/glossary.md` mit den i18n-Dateien der Apps ab.

## Pictorix und HatRack
Pictorix und HatRack bekommen mindestens `auto` (Papier/Graphit) aus `sx.css`.
