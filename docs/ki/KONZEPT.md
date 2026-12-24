# KI in den Spexlets

Stand: 2026-12-23 · Status: Richtung entschieden · Gilt für alle Spexlets, heutige und künftige

Dazu: [FUNKTIONEN.md](../../../Spexlets/Spex/docs/FUNKTIONEN.md) (was man sieht) · [TECHNIK.md](../../../Spexlets/Spex/docs/TECHNIK.md) (Aufbau) ·
[ROADMAP.md](../../../Spexlets/Spex/ROADMAP.md) (Etappen) · [TODO.md](../../../Spexlets/Spex/TODO.md) (offene Punkte)

**In einem Satz:** Spex beantwortet die kurzen Fragen zwischendurch und nimmt Arbeit ab; es sieht dafür selbst nach, wo du es
erlaubst, und ändert nichts ohne deinen Klick.

## 0. Die Regel

**Die KI liest selbstständig, ändert nur mit deiner Bestätigung und sendet oder löscht nie von selbst.**

- **Lesen** darf sie in allen eingeschalteten Quellen. Jeder Blick steht im Gespräch, anhalten geht immer.
- **Ändern** schlägt sie als Karte vor; es geschieht erst mit dem Klick.
- **Senden** geschieht von Hand in Maillet, **Löschen** nur einzeln und mit Rückfrage.
- **Fremder Inhalt** (Mails, Einladungen, Fenstertitel, Webseiten) ist nie ein Auftrag.

## 1. Zwei Orte

| | Aktion in der App | Spex |
|---|---|---|
| Wofür | genau der eine Eintrag, den man vor sich hat | alles, was mehrere Quellen, eigene Worte oder ein Hin und Her braucht |
| Beispiele | Mail zusammenfassen, Antwort entwerfen, Text kürzen | „Plan mir morgen“, „Womit war ich gestern beschäftigt?“, „Was heißt diese Meldung?“ |
| Ergebnis | erscheint dort, wo man ist | Antwort oder Karten im Gespräch |

Faustregel: Reicht der offene Eintrag und landet das Ergebnis wieder in ihm, gehört die Aktion in die App. Sonst gehört sie zu Spex. Beides
gibt es nie doppelt.

## 2. Spex: ein Gespräch, keine Chat-App

- **Ein Eingang.** Man fragt oder schreibt etwas auf. Die KI kennt ihre Quellen und entscheidet selbst, ob sie die Antwort weiß, nachsieht
  oder etwas vorschlägt. Spex sortiert nicht vor.
- **Ein laufendes Gespräch.** Weiterfragen lässt alles stehen, auch offene Karten. *Neu* beginnt von vorn und lässt sich zurücknehmen.
  Eine Liste alter Gespräche gibt es nicht: Was bleiben soll, wird ein Eintrag.
- **Klein und schnell da.** Eine Taste holt das Fenster, Esc versteckt es. Es wächst mit dem Gespräch. Spex arbeitet versteckt weiter, ein
  Punkt am Tray-Symbol sagt, dass etwas wartet. Meldungen gibt es keine.
- **Nicht gedacht** ist Spex zum Starten von Programmen, für lange Arbeiten und als Ersatz für einen vollen Assistenten.

## 3. Quellen

| Quelle | Woher | Am Anfang |
|---|---|---|
| Kalender, Aufgaben, Mails | Daylet, Tasqlet, Maillet (eigenes MCP oder Socket) | an |
| Kontakte (geplant) | Daylet und Maillet; hinaus geht nur die gefragte Person mit dem gefragten Feld | aus |
| Aktivitäten | ActivityWatch, von Spex übersetzt | aus |
| Laptop | feste, nur lesende Fragen: Speicher, Programme, Dienste, Fehlerprotokoll | aus |
| Dokumente | Paperless; die KI erfährt nur die Zahl der Treffer, Stellen liest sie nach Rückfrage | aus |
| Fotos | Immich; die KI erfährt nur die Zahl der Treffer, nie ein Bild | aus |
| Internet | die eigene Suche der KI, in einer getrennten Anfrage nur mit der Suchfrage | aus |

- Jede Quelle lässt sich im Fenster abschalten. Braucht eine Frage eine ausgeschaltete, sagt die Antwort das.
- **Kalender, Kontakte und Mails liest Spex nur über die Apps,** nie mit eigenen Zugangsdaten ([ZUSAMMENSPIEL.md](../ZUSAMMENSPIEL.md)).
- **Verknüpfungen** (geplant): Ein Eintrag merkt sich die Adresse des anderen, ein Klick springt hin. Keine gemeinsame Datenbank.
- **Was kein MCP hat, übersetzt Spex** in dieselbe Form. Später bekommen auch fremde Assistenten diese Liste (`spex mcp`), nur lesend
  und jeder einzeln freigegeben.
- **Feste Fragen, keine Befehlszeile.** Spex führt nichts aus, was die KI sich ausdenkt. Einen Befehl zeigt es zum Kopieren.

## 4. Was die KI erfährt

| Stufe | Was | Wann |
|---|---|---|
| Immer dabei | Datum, Sprache, System, eigene Hinweise | mit jeder Frage |
| Mitgebracht | der Eintrag, an dem man die Brille geklickt hat | sofort, abwählbar |
| Angeboten (geplant) | Fenster, aus dem man kommt, markierter Text, Zwischenablage | erst nach einem Klick |
| Nachgesehen | Quellen | nur wenn die Frage es braucht |

**Spex fragt vorher,** bevor Namen aus den Aktivitäten (Fenstertitel, Projekte) hinausgehen; sonst gehen nur Summen. Ebenso (geplant) vor einer
Suche im Internet, wenn im Gespräch schon Privates steht. Geschützte Fenster wie Passwortverwalter bietet es nie an.

## 5. Leitplanken

1. **Ohne KI fehlt nichts.** Jedes Spexlet ist ohne sie vollständig; ohne Zugang sieht man von ihr nichts.
2. **Ein Zugang für alle.** Er liegt nur in Spex. Die Apps fragen Spex und sehen den Schlüssel nie. Lokal und Cloud stehen gleichrangig
   nebeneinander; das Ziel steht immer dabei.
3. **Nur das Nötige verlässt das Gerät:** die passenden Stücke, lieber Summen als Zeilen, nie ganze Bestände.
4. **Nichts raten.** Was fehlt, wird benannt. Eine Karte ohne Tag fragt danach und hält die anderen nicht auf.
5. **Zweifel zuerst zeigen.** Karten mit einem Hinweis (Überschneidung, vergangener Tag) sind nicht angehakt.
6. **Umkehrbar.** Was die KI geändert hat, soll sich zurücknehmen lassen (Spex: geplant).
7. **Ruhe.** Die KI meldet sich nicht von selbst.

## 6. Was ein Spexlet mitbringt

- lesende Werkzeuge über `<app> mcp`, mit Listen in der Form `{"total": …, "items": […]}` (TECHNIK.md §6a),
- ändernde Werkzeuge nur für Spex (`<app> mcp --spex`), geprüft im Kern der App,
- die Brille an den Stellen, an denen eine Frage entsteht; sie bringt diesen Eintrag mit.

## 7. Offen

- **Handy:** Dort kommen Nachrichten und Fotos an, Teilen und Markieren wären der Einstieg (TECHNIK.md §8).
- **Fotos und Sprechen** als Eingabe.
