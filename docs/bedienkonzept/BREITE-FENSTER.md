# Breite Fenster: ein Prinzip für alle Spexlets

Stand 2026-12-20, vom Nutzer freigegeben. Gilt für die Android-Apps (Maillet, Tasqlet, Daylet), sinngemäß für jede
künftige App mit Leiste unten. Ergänzt Abschnitt 5 von `KONZEPT.md` (Gerüst). Erstes Vorbild: Maillet Android
(`../../../Spexlets/Maillet/android`, Entscheidung A64), dort am 2026-12-20 gebaut; Tasqlet (A54) und Daylet (`../../../Spexlets/Daylet/android/CLAUDE.md`) am selben Tag. Ziel: Das gedrehte Handy und das Tablet geben den
gewonnenen Platz dem Inhalt; man findet alles an derselben Stelle der Reihe wieder.

## Kern (vom Nutzer festgelegt)

1. **Kein Kopf oben.** Die Kopfleiste entfällt zugunsten eines kleinen Zeichens oben in der linken Spalte: die Lupe
   (Suche) auf Hauptansichten, der Winkel (zurück) auf Unteransichten.
2. **Die Leiste unten wird zur Leiste links,** vom Zeichen oben durch eine feine Linie getrennt.
3. **Die Breite wird genutzt, je Ansicht entschieden:** Daten zweispaltig, oder eine schmalere rechte Spalte mit
   dem, was sonst darunter steht (Details, Optionen).

## Weitere Regeln

### Wann es gilt

4. **Eine Schwelle, nicht die Drehrichtung:** breit ist ein Fenster ab **600 dp Breite**. Das trifft das Handy quer,
   das Tablet in beiden Richtungen, das aufgeklappte Faltgerät und die geteilte Ansicht. Keine App sperrt die
   Drehung.
5. **Zwei Spalten ab etwa 680 dp Breite der Inhaltsfläche,** eine Liste mit Detailansicht rechts erst ab etwa 840 dp
   (Tablet quer). Darunter bleibt es eine Spalte, auch im breiten Fenster.

### Die Leiste links

6. **Immer links,** gleich in welche Richtung gedreht wird. Kamera-Aussparung und seitliche Systemleiste werden als
   Abstand gehalten, nie überdeckt: Liegt die Kamera beim Drehen links, rückt die ganze Leiste um den Streifen der
   Aussparung nach rechts (der Streifen bleibt Hintergrund); liegt sie rechts, hält der Inhalt dort Abstand. Darum
   darf der Tropfen in der Mitte stehen, obwohl die Kamera auf seiner Höhe sitzt. Den Streifen neben dem Loch zu
   nutzen (nur das Loch selbst freihalten), brächte etwa 30 dp und lohnt den Aufwand nicht.
7. **Gleiche Einträge, gleiche Reihenfolge wie unten,** der Tropfen bleibt in der Mitte der Reihe. Der Strich der
   offenen Ansicht steht links neben ihr statt darunter. Ein Warnpunkt (z. B. an den Einstellungen) wandert mit.
8. **Harmonisch über die Höhe:** oben Zeichen und Name der App, darunter eine deutliche Linie fast über die ganze
   Breite der Leiste. Darunter steht die Reihe über die ganze übrige Höhe: die erste Ansicht direkt unter der Linie,
   die letzte (Einstellungen) ganz unten am Rand, ohne Abstand, gleiche Abstände dazwischen. Das gilt auch auf hohen
   Fenstern (Tablet). Die Leiste hält unten keinen Platz für die Gestenleiste frei. Ist das Fenster zu niedrig,
   scrollt die Leiste, statt einen Eintrag abzuschneiden.
9. **Unteransichten haben dieselbe schmale Leiste:** oben der Winkel, darunter klein der Titel, eine Linie, darunter
   die Knöpfe der Ansicht über die Höhe verteilt, das Menü „…“ ganz unten. Dieselbe Leiste in Lesen, Bearbeiten,
   Ordnern, Einrichten: Wer sie einmal kennt, kennt alle.

### Aktionen und Titel

10. **Aktionen der Ansicht stehen links in der Leiste,** untereinander. **Die eine Hauptaktion, die etwas abschließt**
    (Senden, Speichern), steht rechts unten unter dem Daumen, in einer rechten Spalte mit ihren Optionen; bei offener
    Tastatur bleibt nur sie als runder Knopf.
11. **Der Titel einer Hauptansicht** ist eine schmale Zeile über dem Inhalt (Titel links, Angaben rechts), die
    mitscrollt. In Unteransichten steht der Titel in der Leiste, über dem Inhalt höchstens die Angaben.

### Platz und Lesbarkeit

12. **Lesetext höchstens etwa 70 Zeichen breit** (Mailtext, Notizen, Beschreibungen). Was an Breite übrig ist, gehört
    einer rechten Spalte oder bleibt Rand; Fließtext läuft nie über 900 dp.
13. **Formulare und Einstellungsseiten höchstens etwa 600 dp breit;** Felder werden nicht über die ganze Breite
    gezogen.
14. **Zwei Spalten lesen sich von links nach rechts.** Gehören die Spalten zusammen (eine Liste, auf zwei Spalten
    verteilt), scrollen sie gemeinsam; sind es verschiedene Dinge (Im Blick links, Nebenbei rechts), scrollt jede
    für sich.
15. **Blätter von unten** (Auswahl, Anhänge, Ordner) werden höchstens 560 dp breit und stehen in der Mitte oder rechts,
    nie über die ganze Breite. **Meldungen** („Rückgängig“) stehen neben der Leiste unten, höchstens 520 dp breit.
16. **Leerzustände** stehen mittig in ihrer Spalte, nicht in der Mitte des ganzen Fensters.

### Tastatur und Drehen

17. **Mit offener Tastatur hat der Text Vorrang:** Felder über dem Text (An, Betreff, Titel) klappen beim Schreiben
    im Text zu einer Zeile, Optionen bleiben als kleine Schalter darin erreichbar, die Hauptaktion bleibt sichtbar.
    Die Tastatur öffnet nie im Vollbild.
18. **Drehen verliert nichts:** Geschriebenes, offene Ansicht, gewählte Einstellungsseite und Scrollstand bleiben.

### Prüfen

19. **Jede Ansicht wird in drei Größen angesehen:** Handy hoch, Handy quer, Tablet hoch (auf dem Emulator mit
    `wm size 1600x2560` und `wm density 320`). Bildschirmfotos der drei Größen gehören zur Abnahme einer
    Oberflächenänderung.

## Gemeinsamer Code: Crate oder nicht?

**Ein Rust-Crate passt nicht.** Die Oberflächen der Android-Apps sind Kotlin mit Compose; ein Crate kann weder
Composables noch Insets oder Fensterklassen liefern. Die Rust-Teile von Tasqlet und Daylet sind Kerne (Daten, Regeln),
keine Oberfläche, und Maillet hat bewusst keinen Rust-Teil (dort A5).

**Gemeinsamer Kotlin-Code lohnt sich,** denn alle drei Apps bauen dasselbe Gerüst: die Schwelle `LocalWide`, die
Leiste unten und links aus derselben Liste von Einträgen, die Leiste der Unteransichten, die Kopfzeile, die Regel für
zwei Spalten und die maximalen Breiten. Das sind etwa 300 Zeilen, die sonst dreimal auseinanderlaufen.

Drei Wege, im Kit (`kit`, „was mehr als eine App teilt“):

| Weg | Wie | Für | Gegen |
|---|---|---|---|
| **A: Kopieren mit Prüfung** (Empfehlung) | `kit/android/` hält die Kotlin-Quellen; ein Werkzeug kopiert sie mit Kopf „Generated … Do not edit“ in jede App, wie heute schon `Palette.gen.kt` aus `@bespex/themes`; ein Prüfskript meldet Abweichungen | gleiches Vorgehen wie bei den Farben, jede App baut allein (auch in CI), kein Veröffentlichen | Kopien; Paketname wird beim Kopieren ersetzt |
| B: Gradle-Modul als Composite Build | jede App bindet `../../kit/android` ein | eine Quelle, sofort wirksam | CI muss das Kit mit auschecken; Repos hängen am Ordneraufbau |
| C: Veröffentlichte Bibliothek | Maven-Artefakt (GitHub Packages) mit Versionen | sauber versioniert | Aufwand für Veröffentlichen und Zugang in jeder CI; für drei eigene Apps zu schwer |

Was gemeinsam wird, bekommt Parameter statt fester Werte: Einträge der Leiste (Symbol, Wort, Ziel), das Zeichen des
Logos, die Farben aus der jeweiligen Palette. Was je App bleibt: welche Ansicht zweispaltig wird und was in die rechte
Spalte kommt (Regel 3).

## Nächste Schritte (Vorschlag)

1. ~~Dieses Prinzip ins Kit~~ (erledigt 2026-12-20).
2. ~~Maillet an die neuen Regeln 12, 13 und 15 angleichen~~ (erledigt 2026-12-20).
3. ~~Den Code aus Maillet als `kit/android/` herauslösen (Weg A) samt Kopierwerkzeug und Prüfung~~ (erledigt 2026-12-20, Maillet nutzt `android/` 1.0.0).
4. ~~Tasqlet und Daylet darauf umstellen~~ (erledigt 2026-12-20, alle drei nutzen `android/` 1.1.0; zweispaltig: Tasqlet Im Blick, Detail und Neu, Daylet der Tag).
