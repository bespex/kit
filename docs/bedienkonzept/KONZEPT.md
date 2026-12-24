# Bedienung, Begriffe und Design: Tasqlet und Maillet

Entwurf, Stand 2026-12-12, dritte Fassung nach deinen Rückmeldungen. Gilt für Tasqlet und Maillet, am Handy und
am Desktop. Die Bilder dazu stehen in `index.html` (gleicher Ordner). Stand der Umsetzung am 2026-12-13: gebaut in
Tasqlet (Desktop D53, D54; Android A42, A43) und Maillet für Android (A31), am Desktop von Maillet in Arbeit (dort
ROADMAP P4 bis P9). Die Entscheidungen aus dem Review vom 2026-12-13 sind hier eingearbeitet, aber **noch nicht
gebaut**: 0.1, Abschnitt 9 und die Stellen, die darauf verweisen. Einzelheiten je App stehen in
`../../../Spexlets/Tasqlet/desktop/docs/Review.md` (R…) und `../../../Spexlets/Maillet/desktop/docs/Review.md` (M…).

## 0. Entschieden (deine Antworten)

| Thema | Entscheidung |
|---|---|
| Rollen statt Sachwörter | Beide Apps teilen Aufbau und Rollen, in Tasqlet bleibt es eine Aufgabe, in Maillet eine Mail |
| Gemerkt | Der Stern der Mail. Die Mail bleibt im Eingang und wird unter „Gemerkt“ gezeigt |
| Wartet auf Antwort | ebenfalls der Stern, an der Mail im Ordner „Gesendet“ (geht technisch, siehe 4.4) |
| Anpinnen | entfällt, Merken ersetzt es |
| Erledigen | nur, was oben steht (Fokus-Karte, geöffnete Ansicht); Listenzeilen kennen „In den Fokus nehmen“ und „Zurückstellen“ |
| Verben | Tasqlet: „In den Fokus nehmen“, „Zu Ideen“. Maillet: „In den Fokus nehmen“, „Merken“ |
| Zwischendurch | entfällt ganz aus Tasqlet |
| Name der Startseite | **Im Blick** (EN: In view) |
| Zwischendurch-Altbestand | wird beim ersten Start „Danach“, am Ende der Liste |
| Ziele in „Neu“ | Fokus · Danach · Idee |
| Suche | der App-Name oben links ist als Logo mit Lupe das Suchfeld (Abschnitt 3.1) |
| Englische Namen | die Platzhalter bleiben |
| Postfächer-Ansicht | gut so (Kacheln); Übersetzung der Ordnernamen nach bekannten Mustern (Abschnitt 4.1) |

### 0.1 Entschieden im Review vom 2026-12-13 (noch nicht gebaut)

| Thema | Entscheidung | Review |
|---|---|---|
| Was „Im Blick“ in Maillet zeigt | alle Mails im Eingang ohne Stern, gelesen oder nicht, gleich wie alt; ohne Nebenbei und ausgeblendeten Altbestand | M1, M2 |
| „Rauschen“ | heißt **Nebenbei** | M3 |
| Zähler | Maillet: Ziel ist 0. Tasqlet: Auskunft, kein Ziel | M1, M10, R11 |
| Zurückgestellte Aufgaben | eigener Abschnitt „Zurückgestellt“ oben unter Ideen | R1 |
| Warten | in beiden Apps sichtbar, mit Alter, ohne Frist | M4, R2 |
| Angefangene Aufgaben | nur die Marke (halb gefüllter Ring); ein Hinweis frühestens nach einer Woche Alltag | R4 |
| Belohnung | belohnt wird das Abschließen: in Tasqlet jede Aufgabe, in Maillet vor allem der leere Eingang | M6, R7, R9 |
| „Heute erledigt“ / „Heute entschieden“ | leise Zahl als Bestätigung, keine Auswertung | M7, R8 |
| Brücke von Maillet nach Tasqlet | die Faustregel (9.4), seit 2026-12-24 dazu die direkte Übergabe *Als Aufgabe*, zuerst am Desktop (`../ZUSAMMENSPIEL.md` §5) | M9, R3 |

## 1. Das gemeinsame Modell

```
        angelegt / eingetroffen
                  │
                  ▼
 ┌─────────────────────────────────┐   zurückstellen    ┌──────────────────────────┐
 │ IM BLICK (Startseite)           │ ─────────────────▶ │ Tasqlet: IDEEN           │
 │  ┌───────────────────────────┐  │                    │ Maillet: GEMERKT         │
 │  │ IM FOKUS (genau eine)     │  │ ◀───────────────── │ (zweiter Reiter)         │
 │  └───────────────────────────┘  │ in den Fokus nehmen│                          │
 │  DANACH (der Rest, geordnet)    │                    │ Mails hier direkt        │
 └────────────────┬────────────────┘                    │ öffnen und entscheiden   │
                  │ erledigt (nur die Fokus-Karte)      └─────────────┬────────────┘
                  ▼                                                   │ erledigt (geöffnet)
              ERLEDIGT (verlässt die Ansicht, liegt im Archiv) ◀──────┘
```

Es gibt nur **drei Zustände: aktuell, aufgehoben, weg.** Alles andere sind Handlungen. „Aufgabe“ ist der
Oberbegriff für alles, was etwas von dir will; in Maillet sagt die Oberfläche trotzdem „Mail“.

| | **Im Blick** | **Zweiter Ort** | **Erledigt** |
|---|---|---|---|
| Frage | Was steht an? | Was habe ich mir aufgehoben? | |
| Tasqlet | Aufgaben in deiner Reihenfolge, #1 ist **Im Fokus** | **Ideen**: oben „Zurückgestellt“ (Aufgaben, die gerade nicht dran sind), darunter noch nicht fertig Gedachtes | Archiv |
| Maillet | alle Mails im Eingang ohne Stern, älteste zuerst, ohne Nebenbei; die älteste ist **Im Fokus** | **Gemerkt**: Mails mit Stern, darunter „Wartet auf Antwort“ | Archiv oder gewählter Ordner |
| Zähler | Maillet: ja, Ziel ist 0. Tasqlet: ja, als Auskunft; kein Ziel | Gemerkt und Zurückgestellt: leise Zahl; Ideen: keine | nein |
| Arbeitsart | entscheiden, tun | Gemerkt: **arbeiten** (öffnen, antworten, erledigen); Ideen: **denken**, Ausgereiftes geht in den Fokus | |

**Lebenslauf:**

- Aufgabe: Idee → ausarbeiten → in den Fokus nehmen → pausieren oder eine andere in den Fokus nehmen → erledigt.
- Mail: Eingang → Im Blick → *eine* Entscheidung (antworten und erledigen, erledigen, ablegen, löschen oder
  merken) → bei „merken“: unter Gemerkt öffnen und wieder entscheiden → erledigt. Ein Zustand „In Arbeit“ ist
  nicht nötig: Wer die Mail wieder öffnet, arbeitet; der Rest, ein begonnener Antwortentwurf, wird erkannt
  („Entwurf liegt bereit“) statt gesetzt.

**Was bewusst unterschiedlich bleibt:** Die Reihenfolge (du bestimmst / die Ankunft bestimmt, doch auch in
Maillet lässt sich eine andere Mail in den Fokus nehmen); die Pause nur in Tasqlet; Antworten,
Ablegen, Nebenbei und „Wartet auf Antwort“ nur in Maillet (in Tasqlet gibt es dafür die Marke „wartet“, 9.1).

## 2. Wörter

| Wort | Bedeutung (in beiden Apps gleich) | DE | EN |
|---|---|---|---|
| **Aufgabe** | Oberbegriff: alles, was etwas von dir will; kein Etikett an Mails | Aufgabe | task |
| **Im Blick** | die Startseite | Im Blick | In view |
| **Im Fokus** | die oberste Karte, genau eine; nur sie wird erledigt | Im Fokus | In focus |
| **Danach** | der Rest der Startseite, in Reihenfolge | Danach | Then |
| **Ideen** | Tasqlet: zweiter Ort | Ideen | Ideas |
| **Gemerkt** | Maillet: zweiter Ort (Mails mit Stern) | Gemerkt | Kept |
| **In den Fokus nehmen** | macht den Eintrag zur obersten Karte (ersetzt „Jetzt“) | | Take into focus |
| **Zu Ideen** / **Merken** | die Geste „nicht jetzt“: Tasqlet „Zu Ideen“, Maillet „Merken“ | | To ideas / Keep |
| **Erledigt** | der Ausgang | Erledigt | Done |
| **Pause** | nur Tasqlet | | |
| **Wartet auf Antwort** | nur Maillet: Gesendetes mit Stern | | Waiting for reply |
| **wartet** | nur Tasqlet: Marke an einer Aufgabe, die an jemand anderem hängt | wartet | waiting |
| **Zurückgestellt** | nur Tasqlet: Abschnitt unter Ideen, Aufgaben aus dem Fokus | Zurückgestellt | Set aside |
| **Nebenbei** | nur Maillet: Post, die man bei Gelegenheit liest (Newsletter, Versandmeldungen); zählt nirgends. Gegenwort ist der Ort „Im Blick“ | Nebenbei | Aside |
| **Altbestand** | nur Maillet: Mails vor einem festen Stichtag, auf Wunsch ausgeblendet; zählt nirgends | Altbestand | Backlog |

**Entfallen:** „Rauschen“ (wertet), „Jetzt“ (als Verb), „Zwischendurch“, „Anpinnen“, „In Arbeit“ bei Mails, „Aufgabe“ als Etikett an
Mails, „Bearbeiten“ als Name eines Orts, „Abgleich“ (die Oberfläche sagt „Synchronisieren“), Inbox, Junk, Trash.

### Der Name der Startseite: Im Blick

Entschieden. **Im Blick** ist die Seite (der Ort, der Reiter), **Im Fokus** ist die oberste Karte darauf. Beide
Wörter gehören zusammen (erst im Blick, dann im Fokus), dürfen aber nie füreinander stehen: Die Karte trägt
deshalb eine kleine Marke „IM FOKUS“ (in beiden Apps, wie das Kennzeichen „ANTWORT DA“), und kein Text nennt
die Karte „im Blick“. Verworfen: Aktuell (heißt auch „auf dem neuesten Stand“), Anstehend, Am Zug, Heute (verspricht
Fristen, D1, D2), Jetzt („Danach“ stünde unter „Jetzt“).

## 3. Bedienung

### 3.1 Leiste und Suche

**Die Suche wandert in den Kopf, und zwar in das Logo:** Der App-Name oben links ist das Suchfeld. Name, Lupe und
Strich sind **ein einziges Logo für beide Apps** (`logo/tasqlet.svg`, `logo/maillet.svg`, je hell und dunkel),
nach deinem Entwurf:

- leichte, mäßig gesperrte Großbuchstaben;
- eine **Lupe größer als die Schrift vor dem Namen**, mit deutlichem Stiel, in der Farbe der App: das Glas oben auf
  Höhe der Großbuchstaben, der Stiel reicht bis auf die Höhe des Strichs. Ein Kreis in Buchstabengröße las sich als „Q“;
- ein **Strich** in Farbe der App, der die ersten vier Buchstaben **ganz unterstreicht** („MAIL“, „TASQ“) und vor „LET“
  endet, von derselben Stärke wie die Lupe;
- das Zeichen vor dem Namen zeigt, was ein Tipp tut: die Lupe öffnet die Suche; auf Unterseiten steht dort ein Winkel
  „‹“ in derselben Höhe (von der Versalhöhe bis zum Strich), der zurückführt (Maillet am Handy, dort A41). Der Name
  steht in beiden Fällen an derselben Stelle, und der Titel einer Ansicht steht auf derselben Grundlinie wie der Name
  im Logo, damit beim Wechsel der Ansichten nichts springt.

Bis 2026-12-14 stand die Lupe rechts vom Namen und der Strich unter „LET“.

Das Logo ist das Tippfeld der Suche (mindestens 48 dp hoch) und steht auf jeder Ansicht oben links. Es gilt am Handy
und kann später auch Kopf, Symbol und Webseite prägen; am Desktop trägt Tasqlet es seit 2026-12-13
ebenso im Kopf und öffnet damit die Suche (dort D54, Strg+F bleibt).
Die Schrift im Logo ist als Pfade gezeichnet (Noto Sans Regular, mit der die Vorlage abgenommen wurde), gebaut mit `tools/logo-paths.py`; die Apps zeichnen genau diese Pfade.

Meine Einschätzung: **besser als eine Lupe am Titel, mit zwei Bedingungen.**

- **Auffindbar:** Die Lupe ist ein sichtbares Symbol in der Farbe der App; ein Name ganz ohne Zeichen würde
  niemand antippen. Die Tippfläche ist der ganze Block aus Name, Lupe und Strich, mindestens 48 dp hoch; beim
  Antippen wird er kurz betont. Die erste Verwendung bekommt einen kurzen Hinweis („Antippen zum Suchen“).
- **Die Suche bekommt einen Bereich.** Sie öffnet mit dem Bereich der Ansicht („In Gemerkt“) und einem Chip
  „Überall“ zum Umschalten. In Postfächern ist der Bereich der gewählte Ordner (wie `Dieser Ordner / Überall` im
  UI-KONZEPT von Maillet).
- **Preis:** Oben links ist die am schwersten erreichbare Ecke für Rechtshänder mit einer Hand. Gesucht wird
  selten, und beim Suchen tippt man ohnehin; der Daumen ruht danach auf der Tastatur. Das Ziehen nach unten
  bleibt dem Synchronisieren (A40).

**Die Leiste danach:**

| | links 1 | links 2 | Mitte | rechts 1 | rechts 2 |
|---|---|---|---|---|---|
| Tasqlet | Im Blick | Ideen | Tropfen + | (leer) | Einstellungen |
| Maillet | Im Blick | Gemerkt | Tropfen ✎ | Postfächer | Einstellungen |

- **Einstellungen** haben das Symbol der Regler und stehen in beiden Apps ganz rechts. Ein roter Punkt daran
  meldet einen Fehler (Konto, Synchronisieren).
- **Postfächer** sind damit in Maillet einen Tipp entfernt, von überall.
- **Der Tropfen steht in beiden Apps immer in der Mitte.** Maillet hat links und rechts je zwei Plätze; in Tasqlet
  bleibt der Platz rechts neben dem Tropfen leer (dort kommt später etwas hin), und die Einstellungen sitzen wie in
  Maillet ganz rechts.

### 3.2 Im Blick: gleicher Aufbau

1. **Kopf:** Marke links mit Strich, rechts leichter Titel „Im Blick“, darunter die Zahlen. Der Name links ist das Suchfeld (3.1).
2. **Im Fokus:** große Karte, immer die oberste.
3. **Danach:** Zeilen derselben Bauart, kleiner.
4. **Fuß:** in Maillet „Nebenbei (n)“ und, falls ausgeblendet, „Altbestand (n)“, beide eingeklappt; in Tasqlet
   „Heute erledigt: n“ (9.3).

| Teil | Tasqlet | Maillet |
|---|---|---|
| Plakette | Nummer, Emoji oder Ring mit Fortschritt | Initialen, Farbe aus dem Namen |
| Titel (Serife) | Aufgabentitel | Betreff |
| Zeile darunter | Schritte, Notiz | Absender · Konto · Alter, dann zwei Zeilen Vorschau |
| Aktionen der Fokus-Karte | ✓ Erledigt · ✎ Bearbeiten · Pause | ✓ Erledigt · ↩ Antworten · Merken · Ablegen · ⋯ |
| Tippen | öffnet die Aufgabe | öffnet die Mail |
| Kennzeichen (Farbe **und** Wort) | wie heute | NEU · ANTWORT DA · ENTWURF LIEGT BEREIT |
| Leer | „Heute ist Luft.“ | „Alles entschieden.“ |

„Antwort da“ rückt an die Spitze: Auf diese Antwort hast du gewartet.

### 3.3 Verben und Gesten

Grundsatz: **Rechts bringt voran, links stellt weg.** Erledigt wird nur, was oben steht.

| Wo | rechts wischen | links wischen |
|---|---|---|
| **Fokus-Karte** | ✓ Erledigt | Zu Ideen / Merken |
| **Zeile unter „Danach“** | ◎ In den Fokus nehmen | Zu Ideen / Merken |
| **Zeile im zweiten Ort** (Ideen, Gemerkt) | ◎ In den Fokus nehmen | keine Belegung |

- **Erledigt** gibt es auf der Fokus-Karte und in der geöffneten Ansicht (Aufgabe, Mail), nie als Wischen in
  einer Liste. Das verhindert das versehentliche Abhaken und sagt: Man erledigt, was man gerade tut.
- Nach „Erledigt“ rückt die nächste Karte nach oben. In Tasqlet steht sie bereit (der Zustand „Bereit“ bleibt).
- **In den Fokus nehmen** macht den Eintrag zur obersten Karte; die bisherige Fokus-Karte rutscht nach unten.
  In Tasqlet ist das die heutige Bedeutung von „Jetzt“. In Maillet merkt sich das Handy nur, *welche* Mail im
  Fokus ist; das ist der einzige lokale Zustand, geht bei einer Neuinstallation ohne Schaden verloren (dann
  gilt wieder die Ankunft) und ist die einzige Stelle, an der Maillet vom Grundsatz „Zustand auf dem Server“
  abweicht.
- **Zu Ideen** (Tasqlet) und **Merken** (Maillet) stellen den Eintrag an den zweiten Ort. Von dort holt ihn
  „In den Fokus nehmen“ zurück; bei einer Mail fällt dabei der Stern weg.
- Symbole: ✓ Erledigt, ◎ In den Fokus nehmen (Ring mit Punkt), Lesezeichen Merken, Glühbirne Zu Ideen.
- Nur Maillet: Antworten, Ablegen, Löschen (zuschaltbar, zweimal tippen). „Rückgängig“ gibt es in jeder Meldung.

### 3.4 Mail merken: der Stern

- **Merken** setzt den Stern (IMAP `\Flagged`). Die Mail bleibt im Eingang. „Im Blick“ zeigt die Mails ohne Stern,
  „Gemerkt“ die mit Stern, die ältesten zuerst, damit nichts versauert. Erledigen oder Ablegen nimmt den Stern
  weg, ebenso „In den Fokus nehmen“. Wer Mails in einem anderen Programm sternt, sieht sie ebenfalls unter Gemerkt.
- **Wartet auf Antwort** ist derselbe Stern, gesetzt an der Mail im Ordner „Gesendet“. Das geht: Ein Ordner
  „Gesendet“ ist ein gewöhnlicher IMAP-Ordner und kennt `\Flagged` wie der Eingang (Gmail zeigt es als Stern). Die
  App setzt den Stern beim Anhängen der Kopie. Legt der Dienst die gesendete Mail selbst ab (Gmail), sucht die App
  die Kopie über die Message-ID und sternt sie dann, mit kurzer Verzögerung. Das prüfe ich beim Bau gegen
  einen echten Server. Kommt die Antwort (`In-Reply-To`, `References`), erscheint sie als „Antwort da“ ganz
  oben, und der Stern an der gesendeten Mail endet. Damit entfällt der Ordner „Wartet“ (A15).
- Unter Gemerkt stehen zwei Bereiche: **Zu erledigen** (Eingang mit Stern) und **Wartet auf Antwort** (Gesendet
  mit Stern, leiser dargestellt).
- **Altbestand:** Mails im Ordner `Tasks` bleiben unter Gemerkt sichtbar, bis sie erledigt sind. Das Kanban am
  Desktop und das Anpinnen entfallen.
- Keine Fristen und keine Erinnerungen (A8). Das Alter wird gezeigt, mehr nicht (9.1).

### 3.5 Tastatur: Text vor Beiwerk

Befund im Quelltext von Tasqlet Android:

- **Neu** (`CaptureScreen.kt`): Das Textfeld nimmt den Rest (`weight(1f)`), aber darunter liegen ein Erklärtext
  und vier große Zielkarten in 2×2 mit Unterzeile, zusammen grob 230 dp, die bei offener Tastatur stehen
  bleiben. Auf einem kleinen Handy (360×640 dp) bleiben dem Feld etwa vier Zeilen.
- **Bearbeiten** (`DetailScreen.kt`): Den Textfeldern fehlt `imePadding()` (es steht nur in Neu, Ideen/Suche und
  Einstellungen). Die Tastatur schiebt die Seite nicht, das Feld bleibt darunter.

Regeln, auch für Maillet (Schreiben):

1. **Das Textfeld bekommt allen Rest.** Fest darunter steht höchstens *eine* Zeile von etwa 56 dp.
2. **Erklärung ist kein Dauertext:** Platzhalter im leeren Feld und ein „?“ im Kopf; sie verschwindet beim Tippen.
3. **Die Ziele sind eine Zeile aus drei Chips** (Symbol und Wort, 44 dp) direkt über der Tastatur. Tippen auf ein
   Ziel speichert, wie heute. Ohne „Zwischendurch“ sind es **Fokus · Danach · Idee**: „Fokus“ nimmt den Eintrag
   sofort in den Fokus, „Danach“ hängt ihn ans Ende der Liste.
4. **Bearbeiten:** `imePadding()` plus Nachführen der Cursorzeile (`BringIntoViewRequester`). Der Titel rollt mit
   dem Text weg, „Fertig“ sitzt im Kopf.
5. **Maillet, Schreiben:** An und Betreff je eine Zeile, der Text bekommt den Rest, „Senden“ sitzt im Kopf,
   „Antwort erwartet“ und Anhang liegen in der Zeile über der Tastatur.
6. **Abnahme:** Auf 360×640 dp sind mit offener Tastatur samt Vorschlagsleiste mindestens **fünf Textzeilen**
   sichtbar, die Cursorzeile ist nie verdeckt, auch nicht nach dem Drehen.

## 4. Maillet: Postfächer

### 4.1 Ordnernamen: ein Muster für alle Server

Der Name auf dem Bildschirm kommt aus der **Rolle** des Ordners, nicht vom Server. Die Rolle findet die App in
dieser Reihenfolge (so arbeitet der Android-Kern in `MailClient.roleOf` schon, nur mit kurzer Namensliste):

1. **Server-Kennzeichen** (IMAP SPECIAL-USE, RFC 6154): `\Sent`, `\Drafts`, `\Trash`, `\Junk`, `\Archive`, `\All`.
   Gilt immer zuerst.
2. **Bekannte Namen**, ohne Groß- und Kleinschreibung, nur das letzte Stück des Pfads (Trenner `/` oder `.`,
   Vorspann wie `INBOX.`, `[Gmail]/`, `[Google Mail]/` entfällt).
3. **Eigener Ordner:** Name bleibt, wie er heißt. In den Einstellungen lässt sich die Rolle von Hand zuweisen.

Namen aus der Praxis, die ins Muster gehören (die heutige Liste kennt nur einen Teil davon):

| Rolle | typische Namen auf Servern |
|---|---|
| Eingang | `INBOX` (immer) |
| Gesendet | Sent, Sent Items, Sent Mail, Sent Messages (iCloud), Gesendet, Gesendete Objekte, Gesendete Elemente |
| Entwürfe | Drafts, Draft, Entwürfe, Entwurf |
| Archiv | Archive, Archives, Archiv, Alle Nachrichten / All Mail (Gmail, Kennzeichen `\All`) |
| Spam | Junk, Junk Email, Junk-E-Mail, Spam, Bulk Mail (Yahoo) |
| Papierkorb | Trash, Deleted, Deleted Items, Deleted Messages (iCloud), Papierkorb, Gelöschte Objekte, Gelöschte Elemente |

Die virtuellen Ordner von Gmail („Markiert“, „Wichtig“) zeigt die App nicht als Ordner: Der Stern ist unser
„Gemerkt“.

**Vorschlag:** Diese Tabelle wird Daten in `../Data/folder-roles/v1/` (öffentlich, geprüft wie die Anbieterlisten),
mit Rolle, Namensmustern und den Anzeigenamen je Sprache. Maillet Desktop (Rust) und Maillet Android (Kotlin)
lesen sie beide statt eigener Listen im Code, sodass beide Apps denselben Ordner gleich benennen und ein neuer
Dienst ohne Release dazukommt.

| Rolle | Deutsch | Englisch | Symbol |
|---|---|---|---|
| Eingang | **Eingang** | Inbox | Ablage mit Mulde |
| Gesendet | **Gesendet** | Sent | Papierflieger |
| Entwürfe | **Entwürfe** | Drafts | Blatt mit Stift |
| Archiv | **Archiv** | Archive | Kiste |
| Spam | **Spam** | Spam | durchgestrichener Kreis |
| Papierkorb | **Papierkorb** | Trash | Korb |
| Postausgang | **Postausgang** (nur wenn etwas wartet) | Outbox | Papierflieger, bernstein |

Die Anzeige folgt der Sprache der App, nicht der des Mail-Dienstes. „Spam“ statt „Junk“, weil es jeder kennt.
Pfade erscheinen als „Projekte › Atlas“, nie als `INBOX.Projekte.Atlas`.

### 4.2 Aufbau (abgenommen)

1. Kopf mit Titel „Postfächer“; bei mehreren Konten darunter Pillen „Alle · Privat · Arbeit“.
2. **Eingang** als große Kachel mit der Zahl der Ungelesenen.
3. **Postausgang**, nur wenn etwas wartet: bernsteinfarbener Streifen mit „Jetzt senden“.
4. **Fünf kleine Kacheln:** Entwürfe, Gesendet, Archiv, Spam, Papierkorb.
5. **Meine Ordner** als Karten in zwei Spalten mit Farbpunkt (Kategorien wie am Desktop), „Neuer Ordner“ als
   gestrichelte Karte; Unterordner mit „›“ eine Ebene tiefer; ab acht Ordnern ein Suchfeld.

Zahlen nur, wo etwas zu tun ist: Eingang, Entwürfe, Postausgang. Archiv, Gesendet, Spam und Papierkorb zeigen
keine Zahl.

### 4.3 Schluss mit grauen Knöpfen

| Art | Gestalt | Beispiel |
|---|---|---|
| **Ort** | Karte oder Kachel mit Symbol und Wort | Postfächer, Konten, Abschnitte der Einstellungen |
| **Verb** | runder Symbolknopf, gezeichnete Linie | ✓, ↩, ◎, Lesezeichen |
| **Wahl** | Chip, Segment oder Schalter | Ziele in „Neu“, Konto-Pillen, „Antwort erwartet“ |
| **Hauptaktion** | gefüllt in der Akzentfarbe, höchstens einer pro Seite | der Tropfen, „Senden & erledigt“ |

## 5. Gemeinsame Gestaltung

| Thema | Regel |
|---|---|
| Gerüst | Kopf mit Marke, Strich und leichtem Titel; Leiste als ruhiger Streifen mit Haarlinie; Tropfen in der Mitte (A34, A35, A38). In breiten Fenstern (ab 600 dp: Handy quer, Tablet) kein Kopf, die Leiste steht links unter dem Zeichen der App, die Breite trägt zwei Spalten oder eine rechte Spalte: `BREITE-FENSTER.md` |
| Farbe | je App eine Akzentfarbe (Tasqlet Rostrot, Maillet Petrol). Zustandsfarben in beiden gleich: grün erledigt, bernstein wartet, rot Fehler. Nie Farbe allein, immer ein Wort dazu |
| Schrift | deine Worte in Serife, alles, was die App sagt, in der Systemschrift (A37) |
| Karten | gleiche Rundung, weicher Schatten; die Fokus-Karte mit Akzentkante und warmem Schein (A33) |
| Symbole der Leiste | feine Linie, runde Enden. **Ruhig:** ganz neutral grau. **Offen** (die Seite wird gezeigt): Linie dunkel, und genau ein Teil in der Akzentfarbe, nämlich der, der im Symbol „lebt“: Im Blick der Fokuspunkt, Ideen der Glühfaden, Gemerkt der Stern, Postfächer die Mulde, Einstellungen ein Reglerknopf; dazu das Wort in Akzent und der kurze Strich (A38) |
| Zeilen | 56 bis 76 dp, runde Plakette links |
| Zähler | deutlich nur beim Fluss (Im Blick, Eingang, Entwürfe); beim Bestand höchstens eine leise Zahl (Gemerkt, Zurückgestellt). Nur in Maillet ist 0 das Ziel |
| Rückmeldung | kurzer Impuls beim Festlegen, Meldung mit „Rückgängig“ für sechs Sekunden (zehn, wenn sie eine zweite Aktion anbietet), keine Bestätigungsfragen (Ausnahme: Löschen); Wortlaut siehe 9.2 |
| Bewegung | die Karte gleitet dorthin, wohin sie geht: nach rechts = voran, nach links = weg; der Moment des Abschließens siehe 9.3 |
| Leerzustände | ein ruhiger Satz, dazu leise die Zahl des Tages (9.3) |
| Zeit | keine Fristen, keine Erinnerungen, keine Zeitmessung (D1, D2, A8) |

## 6. Der Desktop zieht nach

| Bereich | Änderung |
|---|---|
| Reiter Tasqlet | Aufgaben → **Im Blick**; Ideen bleibt, Delegiert entfällt (Tasqlet D53) |
| Reiter Maillet | Eingang → **Im Blick**, Aufgaben (Kanban) → **Gemerkt**, Postfächer bleibt |
| Im Blick in Maillet | erste Mail als große Fokus-Karte, die anderen darunter (Danach) statt Kartenraster; Codes bleiben die betonte Karte |
| Zwischendurch | die Fußleiste in Tasqlet Desktop entfällt, ebenso das Ziel `Alt ⇧ ⏎`, `--inter` und der Eintrag in Tray und MCP |
| Aktionen | dieselben Symbole; `E` Erledigt bleibt; `T` (Aufgabe) wird zu **Keep, Taste `K`**; `P` (Anpinnen) entfällt |
| Bedienkonzept Maillet | „Bestand“ verliert sein Beispiel (Angepinntes); Abschnitt 3.3 ist neu zu fassen |
| Postfächer | derselbe Kachelaufbau im Fenster, Reiter je Konto bleiben |
| Tray | Maillet: Zahl = Mails in „Im Blick“, gelesen oder nicht (ohne Nebenbei, ohne Altbestand); Gemerkt zählt nicht. Tasqlet: Zahl = Aufgaben in „Im Blick“ ohne wartende, als Auskunft |

## 7. Was noch offen ist

Die großen Fragen sind beantwortet. Eine Kleinigkeit sehen wir am echten Handy:

1. **Das Markenzeichen mit der Lupe:** Größe der Lupe, Länge des Strichs und Abstände. Erst im Bau am echten Handy beurteilbar.

## 8. Folgen für die Repositories (nichts angelegt)

Dies ändert den gestern abgenommenen Click-Dummy von Maillet Android an mehreren Stellen: Name der Startseite
(A12), Aufgaben-Ordner und Ordner „Wartet“ (A15, A22, A23), Anpinnen. Bei Tasqlet Android betrifft es A32
(„Jetzt“, Wischen), A33 (Plakette ⚡), A36 (Ziele) und die Leiste mit der Suche (A36, A38).

| Repository | Änderung |
|---|---|
| **Tasqlet** (Core, Desktop) | Zwischendurch aus Datenmodell, CLI, MCP, Tray und Popover entfernen, Altbestand nach „Danach“; Reiter „Im Blick“. Eine Entscheidung des Desktops (`D…`), die dort einzutragen ist |
| Tasqlet Android | Tastatur in Neu und Bearbeiten (unabhängig, zuerst); „Im Blick“; Suche im Kopf; „In den Fokus nehmen“ und „Zu Ideen“ per Wischen, Erledigt nur auf der Fokus-Karte; Ziele als drei Chips |
| Maillet Android | Fokus-Karte auf „Im Blick“; Reiter „Gemerkt“ mit Stern (Eingang und Gesendet); Postfächer in der Leiste mit Kacheln, Suche im Kopf; Rollen aus `Data`; Tastatur beim Schreiben; Anpinnen entfernen |
| Maillet (Desktop) | Reiter „Im Blick“ und „Gemerkt“, Kanban und Anpinnen entfallen, Fokus-Karte, Kacheln, Rollen aus `Data` |
| **Data** | neuer Datensatz `folder-roles/v1/` mit Schema und Prüfung |
| Doku | neue Entscheidungen in beiden Android-Repositories und in Tasqlet; dieses Konzept zieht danach in ein gemeinsames Dokument (Vorschlag: `kit`) |

Reihenfolge-Vorschlag: 1) Tastatur-Fehler in Tasqlet Android (klein, keine Namensfrage), 2) Ordnerrollen in
`Data` und in beiden Maillet-Apps (rein technisch, sofort sichtbar), 3) „Im Blick“, „In den Fokus nehmen“ und
Zwischendurch-Entfall in Tasqlet, 4) Gemerkt mit Stern und Postfächer in Maillet, 5) Desktop. Aufgaben lege ich
erst an, wenn du das Konzept freigibst.

## 9. Regeln aus dem Review vom 2026-12-13 (noch nicht gebaut)

### 9.1 Warten und Alter

- Wartendes tritt zurück: leisere Schrift, davor ein bernsteinfarbener Punkt und das Wort „wartet“, dahinter das
  Alter („seit 9 Tagen“).
- **Der Punkt nennt den Zustand, nicht das Alter.** Er sieht nach einem Tag aus wie nach acht Wochen. Nach Alter
  wird nichts eingefärbt, hervorgehoben oder gemeldet: Ein Alter ist keine Frist.
- Stufen: „seit heute“, „seit gestern“, „seit n Tagen“, ab acht Wochen „seit n Wochen“.
- Auch Aufgehobenes (Gemerkt, Zurückgestellt) zeigt sein Alter, ohne Punkt. Das Älteste steht oben.
- Wartendes zählt nie in der Zahl am Tray.

### 9.2 Wortlaut der Meldungen

- Eine Meldung nennt die Sache und bestätigt die Handlung: „Erledigt: ‹Titel›“.
- Den Ort nennt sie nur, wenn man ihn gerade selbst gewählt hat („In „Receipts“ abgelegt“).
- Kein Wort aus der Technik. Titel und Betreffs werden auf etwa 40 Zeichen gekürzt.

### 9.3 Belohnung

- **Belohnt wird das Abschließen**, sonst nichts: nicht das Erfassen, Verschieben oder Merken.
- **Die Gewichtung ist verschieden.** In Tasqlet ist jede Aufgabe ein Moment: Haken, Gleiten, kurze Ruhe, dann erst
  die nächste Karte. In Maillet folgt die nächste Mail sofort; der große Moment ist der leere Eingang.
- Am Handy gehört der Impuls „bestätigt“ (`CONFIRM`) allein diesem Moment: in Tasqlet der erledigten Aufgabe, in
  Maillet dem leeren Eingang.
- **Die Zahl des Tages** („Heute erledigt: 4“, „heute 14 entschieden“) ist Bestätigung, keine Auswertung: kein Ziel,
  kein Vergleich, keine Serie, kein Verlauf, nichts davon im Tray. Bei null steht sie nicht da.
- Kein Ton, kein Konfetti, keine Punkte. Bei reduzierter Bewegung Überblenden. Nichts davon blockiert die Bedienung.

### 9.4 Mail oder Aufgabe

Faustregel für alle, die beide Apps nutzen: Was sich durch Antworten erledigt, bleibt in Maillet unter Gemerkt. Was
Arbeit braucht, wird eine Aufgabe in Tasqlet, und die Mail ist erledigt. Nichts wird in beiden Apps geführt. *Weitergeben* › *Als Aufgabe* legt sie an und merkt
sich die Mail als Arbeitsmittel (entschieden 2026-12-24, `../ZUSAMMENSPIEL.md`).
