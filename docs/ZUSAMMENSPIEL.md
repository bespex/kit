# Zusammenspiel: Daylet, Maillet, Tasqlet und Spex

Stand: 2026-12-24 · Status: Richtung entschieden, noch nichts gebaut · Aufgaben: `TODO.md` und `ROADMAP.md` der Apps und des Kits

**In einem Satz:** Drei Apps, jede für sich vollständig, geben einander Einträge weiter und kennen dieselben Menschen. Spex fragt
alle drei und hat keinen eigenen Zugang zu den Konten.

## 1. Die fünf Regeln

1. **Jede App ist allein vollständig.** Die anderen sind Mehrwert, nie Voraussetzung (Daylets Vision §7).
2. **Jede Art von Eintrag hat genau ein Zuhause.** Nur dort wird sie geändert, dort liegen ihre Fachregeln.
3. **Apps lesen von Servern, Spex liest von Apps.** Spex bekommt keine Passwörter für Kalender, Kontakte oder Mail.
4. **Weitergeben geht ohne KI.** Was ein Knopf kann, braucht kein Spex. Spex ist für mehrere Quellen und eigene Worte da.
5. **Verweisen statt kopieren.** Ein Eintrag merkt sich die Adresse des anderen, nicht seinen Inhalt.

## 2. Wer ist wofür da?

| | Leitfrage | Zuhause von | Bewusst nicht |
|---|---|---|---|
| **Maillet** | Was kommt herein? | Mails, Entwürfe, „Wartet auf Antwort“ | Aufgaben führen, Kalender zeigen |
| **Daylet** | Was bedeutet die Zukunft für heute? | Termine, Vorbereitungen, freie Zeit | Aufgaben mit mehreren Schritten |
| **Tasqlet** | Was tue ich jetzt? | Aufgaben, Ideen, Schritte | Fristen, Erinnerungen, Kalender |
| **Spex** | Kurze Frage, mehrere Quellen | nichts Dauerhaftes, nur den KI-Zugang | eigene Daten, eigene Konten |

Eine fünfte App für Kontakte braucht es nicht. Menschen sind ein gemeinsamer Bezug, kein eigener Arbeitsort.

## 3. Datenzugriff

### 3.1 Wer liest was woher?

| Daten | Quelle | Desktop | Handy | Spex bekommt sie von |
|---|---|---|---|---|
| Termine | CalDAV | nur Daylet | Daylet, aus dem System (DAVx⁵) | Daylet |
| Kontakte | CardDAV | **Daylet und Maillet**, mit demselben Baustein | beide, aus dem System | Daylet oder Maillet |
| Mails | IMAP, Microsoft Graph | nur Maillet | Maillet (IMAP) | Maillet |
| Aufgaben | Tasqlets Datei und Abgleich | nur Tasqlet | Tasqlet | Tasqlet |
| Belegt und frei | berechnet aus Terminen | Maillet fragt Daylet | später | Daylet |

### 3.2 Kontakte: beide Apps, ein Baustein

Kontakte sind der einzige Bestand, den zwei Apps ständig selbst brauchen:

- **Daylet:** Geburtstage und Orte. Gibt es schon.
- **Maillet:** Adressen vorschlagen, Mails von Bekannten in den Blick holen, vor Doppelgängern warnen (T147, offen).

| Weg | Bewertung |
|---|---|
| Maillet fragt Daylet | Ohne Daylet fehlen die Kontakte. Verletzt Regel 1 |
| Spex liest selbst | Ein dritter Leser mit Passwort, ohne Nutzen für Maillet. Verletzt Regel 3 |
| **Beide Apps lesen, mit demselben Code** | **Entschieden.** Es gibt keinen doppelten Code, und jede App läuft allein |

- `daylet-dav` kennt Daylet nicht und war von Anfang an zum Umziehen gedacht (dort `umsetzung.md` §2). Es wird zu `bespex-dav`.
- Dazu kommt das Lesen der Adressbücher, das heute in `daylet-view/src/dav.rs` steckt (`Cards`, `read_cards`).
- Neu ist ein gemeinsames `Contact`: Name, Mailadressen, Telefon, Anschrift, Geburtstag. Daylet liest heute nur Geburtstag und Anschrift.
- Beide Apps bieten dasselbe Werkzeug `find_contact` an. Spex fragt, was installiert ist, und fasst Doppelte über die `UID` zusammen.
- An die KI geht nur die gefragte Person mit dem gefragten Feld, nie das Adressbuch (T103).
- Vorerst wird nur gelesen. *Kontakt anlegen* am Desktop wäre später Sache von Maillet.

### 3.3 Konten: einmal einrichten, überall anbieten

Die Apps erkennen Konten, die eine andere schon eingerichtet hat:

1. Richtet eine App ein Konto ein, trägt sie es in `~/.config/bespex/accounts.json` ein: Anbieter, Benutzer, Adressen, Dienste und wo im
   Schlüsselbund das Passwort liegt. **Das Passwort selbst steht nie darin.**
2. Eine andere App bietet an: „Kontakte aus deinem Konto bei mailbox.org nutzen? Eingerichtet in Daylet.“
3. Erst nach dem Klick liest sie das Passwort, prüft die Verbindung und legt **ihre eigene Kopie** im Schlüsselbund ab.
4. Wird die Anmeldung später abgelehnt, schaut sie nach, ob die andere App ein neues Passwort hat, und bietet es an.

Die eigene Kopie ist Absicht: Entfernt man das Konto in Daylet, läuft Maillet weiter.

**Grenzen:**

- Ein App-Passwort gilt bei manchen Anbietern nur für einen Dienst. Dann muss man ein zweites eingeben.
- Google ist für Daylet kein Ziel. Wer nur Gmail hat, bekommt am Desktop so keine Kontakte. In Maillet ist das Kontakte-Konto deshalb
  unabhängig vom Mail-Konto.

## 4. Architektur

```
   IMAP / Graph          CalDAV · CardDAV            eigener Speicher
        │                 │            │                    │
        │      ┌──────────┘            │                    │
   ┌────▼──────▼──┐              ┌─────▼──────┐       ┌─────▼──────┐
   │   MAILLET    │◄────────────►│   DAYLET   │◄─────►│  TASQLET   │
   └──────▲───────┘              └─────▲──────┘       └─────▲──────┘
          │        weitergeben, öffnen, fragen (ohne KI)    │
          └────────────────┬───────────┴────────────────────┘
                           │ dieselben Werkzeuge
                     ┌─────┴─────┐
                     │   SPEX    │──► KI
                     └───────────┘──► Paperless, Immich, ActivityWatch
```

Paperless und Immich liest Spex weiter selbst, denn dafür gibt es keine App im Trio.

### 4.1 Gemeinsame Bausteine im Kit

| Baustein | Inhalt | Heute |
|---|---|---|
| `bespex-dav` | CalDAV/CardDAV, Kontakte, Anbieterliste | nur in Daylet |
| `bespex-spexlet` | Socket, Einzelinstanz, MCP-Server, Geschwister finden und starten, `accounts.json` | `mcp.rs` liegt dreimal vor (je 146 Zeilen), `instance.rs` und `autostart.rs` ähnlich |
| `interop.md` | Adressen, Weitergeben, Konten | geplant (K7) |
| `mcp.md` | Werkzeuge, Form der Listen, Rechte | geplant (K7) |

### 4.2 Ein Vertrag, zwei Türen

Heute spricht Spex mit Daylet und Tasqlet über `<app> mcp`, mit Maillet über einen eigenen Socket. Künftig hat jede App **eine**
Werkzeugliste, erreichbar auf zwei Wegen:

- **Socket** `$XDG_RUNTIME_DIR/bespex/<app>.sock` für die Familie. Maillet liegt schon dort, Daylet und Tasqlet haben eigene Ordner.
- **`<app> mcp`** für fremde Assistenten, wie heute.

| Werkzeug | Maillet | Daylet | Tasqlet |
|---|---|---|---|
| Listen und lesen | `list_mails`, `read_mails` | `list_events`, `list_preparations`, `free_time` | `list_tasks`, `read_tasks` |
| `find_contact` | neu | neu | – |
| `busy`: belegte Zeiten ohne Titel und Ort | – | neu | – |
| `draft`: vorausgefülltes Formular öffnen | `compose` | neu | neu |
| `open {address}` | neu | neu | neu |
| `links {address}`: Was verweist darauf? | – | neu | neu |
| `undo` | – | neu | neu |

### 4.3 Adressen und Verknüpfungen

| Eintrag | Adresse | Warum |
|---|---|---|
| Mail | `mid:<Message-ID>` | Standard, bleibt beim Verschieben gleich; Tasqlet erkennt es schon als Mail |
| Termin | `daylet://event/<UID>/<Tag>` | auf Handy und Desktop dieselbe Kennung |
| Aufgabe, Idee | `tasqlet://item/<ID>` | feste Kennung |

- **Gespeichert wird beim Verweisenden:** Tasqlet hält es als Arbeitsmittel, Daylet in seinen eigenen Daten. Maillet speichert nichts.
- **Die Gegenrichtung wird gefragt:** Zeigt Maillet eine Mail, fragt es Tasqlet und Daylet mit `links`, ob etwas daran hängt.
- Fehlt das Ziel, steht dort „nicht mehr vorhanden“. Nichts verschwindet oder verschiebt sich von selbst mit.

## 5. Funktionen: die Wege zwischen den Apps

| | Weg | Ohne KI | Mit Spex zusätzlich |
|---|---|---|---|
| **W1** | Mail → Aufgabe | *Als Aufgabe*: Betreff wird Titel, die Mail wird Arbeitsmittel | mehrere Aufgaben aus einer Mail, mit Schritten |
| **W2** | Mail → Termin | *Als Termin*: Daylets Blatt mit Betreff und Verweis | Tag, Zeit und Ort aus dem Text |
| **W3** | Einladung → Zusage | Maillet antwortet, Daylet trägt ein und zeigt vorher „frei“ oder „überschneidet sich“ | – |
| **W4** | Freie Zeit → Mail | *Freie Zeiten einfügen* beim Schreiben, aus Daylet | Antwort, die auf die Frage eingeht |
| **W5** | Vorbereitung → Aufgabe | *In Tasqlet planen*; Daylet behält die eine Zeile und zeigt, wenn die Aufgabe fertig ist | Vorschlag der Schritte |
| **W6** | Termin → Mail | *Schreiben an …* mit Adressen aus den Kontakten | Text der Mail |
| **W7** | Mensch | Blatt zur Person: Adressen, Geburtstag, nächster Termin, letzte Mail | „Wann habe ich zuletzt mit Anna geschrieben?“ |

**Beispiel Geburtstagsfeier:** Die Einladung kommt in Maillet an. *Zusagen* antwortet, und der Termin steht in Daylet. Daylet schlägt
„Geschenk besorgen“ vor. Ist mehr zu tun, wird daraus mit *In Tasqlet planen* eine Aufgabe. Ist sie erledigt, schrumpft in Daylet der Schatten.

**Bleibt draußen:** ein gemeinsames Dashboard, Fristen in Tasqlet, automatisches Übernehmen ohne Klick und eine gemeinsame Datenbank.

### Wo Spex den Unterschied macht

- Fragen über mehrere Apps: „Was muss ich vor dem Termin am Dienstag noch klären?“
- Aus einem Text werden mehrere verbundene Einträge.
- Einen Tag planen, aus Terminen, Aufgaben und freier Zeit.

## 6. Oberfläche

**Vier Apps, ein Handgriff.** Der gemeinsame Rahmen steht im Kit (K9). Neu sind vier Dinge, die überall gleich aussehen:

**1. Weitergeben:** ein Knopf an derselben Stelle, mit den Symbolen der Ziel-Apps. Fehlt eine App, fehlt ihr Eintrag.

```
┌ Maillet ─────────────────────────────────────────┐
│ ✓ Erledigt   ↩ Antworten   ⇢ Weitergeben   ⋯     │
│                            ├ ◎ Als Aufgabe       │
│                            ├ ☀ Als Termin        │
│                            └ ◌ Spex fragen       │
│ Einladung zum Sommerfest                         │
│ Gehört dazu:  ◎ Salat machen   ☀ Sommerfest, Sa  │
└──────────────────────────────────────────────────┘
```

**2. Gehört dazu:** eine leise Zeile mit den verbundenen Einträgen. Ein Klick springt in die andere App.

**3. Verbindungen:** dieselbe Einstellungsseite in allen Apps: Konten, Kontakte, gefundene Geschwister, Spex.

**4. Person:** ein Klick auf einen Namen öffnet überall dasselbe kleine Blatt (W7).

**Bestätigen, je nachdem, wer handelt:**

| Auslöser | Was geschieht |
|---|---|
| Knopf, und alles ist klar (W1) | wird sofort angelegt, Meldung mit *Rückgängig* |
| Knopf, und etwas fehlt (W2) | das Formular der Ziel-App öffnet sich, vorausgefüllt |
| Vorschlag der KI | Karte in Spex, erst der Klick legt an |

**Getrennte Fenster bleiben.** Ein gemeinsames Fenster würde die Eigenständigkeit kosten und aus drei ruhigen Apps eine volle machen. Die
Verbindung entsteht durch das Springen.

## 7. Handy

- Kontakte und Termine kommen weiter aus dem System. `bespex-dav` braucht dort nur Daylet, für seine eigene Liste.
- W1 und W2 gehen zuerst über Adressen und Teilen. Tasqlet hat das Teilen-Ziel schon.
- Fragen zwischen den Apps (`links`, `busy`, `find_contact`) brauchen den Dienst mit Prüfung der Signatur (Spex T35) und dauerhafte
  Release-Schlüssel (T34). Das kommt zuletzt.

## 8. Reihenfolge

Jede Etappe bringt für sich etwas, auch wenn danach Pause ist.

| Etappe | Ergebnis | Wo |
|---|---|---|
| **G1 Mail wird Aufgabe** | *Als Aufgabe* in Maillet, ein Klick in Tasqlet öffnet die Mail | Maillet P23, Tasqlet 3.4 |
| **G2 Gemeinsames Fundament** | `bespex-spexlet` und `bespex-dav`, einheitliche Sockets, beide Verträge | Kit K7, K10, K11; Umstellung je App |
| **G3 Kontakte** | Maillet kennt das Adressbuch, Konten werden angeboten, Spex findet Personen | Maillet P24, Daylet E19, Spex E28 |
| **G4 Verbinden** | W2 und W5, *Gehört dazu*, Springen in alle Richtungen | Maillet P25, Daylet E20, Tasqlet 3.5, Spex E8 |
| **G5 Termine und Mail** | W3, W4, W6 und W7 | Maillet P26, Daylet E21 |
| **G6 Spex rund** | *Rückgängig*, verbundene Karten, eine Schnittstelle für alle Quellen | Spex E26, E8, E20 |
| **G7 Handy** | dieselben Wege am Handy | Spex E7, Maillet E10 |

Die offenen Abnahmen im Alltag gehen G2 voraus, weil G2 alle Apps anfasst.

## 9. Risiken

| Risiko | Gegenmittel |
|---|---|
| Apps mit verschiedenen Ständen verstehen einander nicht | Werkzeugliste abfragen; was fehlt, wird nicht angeboten |
| G2 beschädigt Funktionierendes | eine App nach der anderen umstellen, Daylet zuerst |
| Fremder Text aus Mails wird zum Auftrag | gilt weiter als `foreign`; Weitergeben füllt nur Felder |
| Zu viele Knöpfe | alles unter *Weitergeben*, nichts Neues in den Listen |
| Schlüsselbund schützt nicht vor anderen Programmen desselben Benutzers | gilt heute schon; deshalb liest eine App erst nach dem Klick |

## 10. Entschieden am 2026-12-24

| Thema | Entscheidung |
|---|---|
| Kontakte | Daylet und Maillet lesen sie beide selbst, mit gemeinsamem Baustein; Spex fragt die Apps |
| *Als Aufgabe* | geht direkt von Maillet nach Tasqlet, zuerst am Desktop |
| Konten | werden angeboten; jede App behält ihre eigene Kopie |
| Apps | es bleiben vier getrennte Apps |
