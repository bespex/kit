# KI in den Spexlets

Stand: 2026-12-23 · Status: Richtung entschieden (§0), Einzelheiten im Entwurf · Gilt für alle Spexlets, heutige und künftige

Dazu: [FUNKTIONEN.md](../../../Spexlets/Spex/docs/FUNKTIONEN.md) (jede KI-Funktion im Einzelnen) · [TECHNIK.md](../../../Spexlets/Spex/docs/TECHNIK.md) (Aufbau) ·
[ROADMAP.md](../../../Spexlets/Spex/ROADMAP.md) (Etappen) · [TODO.md](../../../Spexlets/Spex/TODO.md) (Aufgaben und offene Punkte)

**In einem Satz:** Jedes Spexlet bleibt klein und ruhig; zusammen bilden sie ein lokales Gedächtnis des eigenen Alltags,
das eine KI verstehen und bedienen kann, damit der Mensch weniger abtippt, sucht und überträgt und mehr entscheidet.

## 0. Die Regel und der Weg (entschieden 2026-12-23)

**Die KI liest selbstständig, ändert nur mit deiner Bestätigung und sendet oder löscht nie von selbst.**

Spex ist ein **Agent**: Auf eine Frage oder einen Auftrag hin sucht er selbst in Daylet, Tasqlet und Maillet, verbindet, was
er findet, fasst zusammen, wertet aus und schlägt vor, etwa einen Tagesplan aus allen Aufgaben und Terminen.

- **Lesen** darf er ohne zu fragen, in allen Spexlets, solange der Auftrag läuft. Man sieht jeden Schritt und kann anhalten.
- **Ändern** (Termin, Aufgabe, Idee, Schritte) schlägt er vor; es geschieht erst, wenn man es übernimmt.
- **Senden:** Er hält an und öffnet Maillets Schreibfenster mit dem Entwurf. Gesendet wird dort, von Hand.
- **Löschen:** Er fragt einzeln nach.
- **Fremder Inhalt** (Mails, Einladungen) ist nie ein Auftrag. Weil er nur lesen kann, richtet er damit nichts an.

Gebaut wird in vier Schritten: Lesezugang über MCP für alle drei Apps; der Agent in Spex, nur lesend; Vorschläge zum
Übernehmen; die Brille in Tasqlet und Daylet, die denselben Agenten mit einem Eintrag, dem Tag oder dem Posteingang
beginnen lässt. Wo die Abschnitte unten etwas anderes sagen, gilt dieser.

## 1. Die Idee

Einzelne Apps mit eingebauter KI gibt es viele. Ihr Nutzen endet am Rand der App. Der Alltag endet dort nicht: Was
in einer Nachricht steht, wird ein Termin, der Termin eine Vorbereitung, die Vorbereitung eine Aufgabe, die Aufgabe eine
Antwort. Heute trägt der Mensch das von Hand von einer App in die nächste oder behält es im Kopf.

Die Spexlets haben dafür eine seltene Ausgangslage: Sie gehören zusammen, folgen denselben Regeln und halten ihre Daten
lokal. Daraus wird ein **gemeinsames Konzept statt einer KI-Funktion je App**:

- **Ein Zugang** zur KI für alle Spexlets.
- **Ein Kontext:** die Spexlets kennen einander und geben der KI, was sie für eine Frage braucht, nicht mehr.
- **Eine Sprache für Fähigkeiten:** Jedes Spexlet beschreibt, was es kann (lesen, vorschlagen, tun), in derselben Form.
  Die eigene KI und fremde Assistenten (über MCP) nutzen genau diese Beschreibung.
- **Ein Bedienmuster:** KI sieht in jedem Spexlet gleich aus, fühlt sich gleich an und lässt sich gleich zurücknehmen.

## 2. Das Gemeinsame: Spex

Richtung (2026-12-22): **etwas Gemeinsames schaffen, einfach zu nutzen, aber nur da, wenn man es braucht.**
Arbeitsname **Spex**.

Spex ist zweierlei: der **Ort, den man ruft**, und die **eine Stelle, über die jede Anfrage an eine KI läuft** (das
Gateway). Zugang und Schlüssel liegen nur dort. Ein Spexlet mit einer KI-Aktion fragt Spex und sieht den Schlüssel nie.
Später können auch andere be-spex-Apps diesen Weg nutzen (FamilyDeck, CodeDeck); fremde Programme erst danach und nur
mit ausdrücklicher Erlaubnis je Programm.

Am Desktop ist Spex ein eigenes kleines Programm im Tray, ohne Hauptfenster:

| Wo | Wie man Spex ruft | Was erscheint |
|---|---|---|
| Desktop | eine Taste, überall; oder aus dem Tray eines Spexlets | ein schmales Feld mittig: tippen, einfügen, Datei oder Bild hineinziehen |
| Handy | *Teilen → Spex*; markierter Text → *Spex*; eine Kachel in den Schnelleinstellungen | dasselbe Feld, dazu das Mikrofon |
| In einem Spexlet | ein Knopf an der Stelle, wo es passt (an der Mail, am Termin, an der Aufgabe) | dasselbe Feld, mit diesem Eintrag als Ausgangspunkt |

**Am Handy ist das möglich und besonders sinnvoll:** Dort kommen Nachrichten und Fotos an, dort ist Abtippen am
mühsamsten. Es geht nicht alles: Eine Taste „überall“ gibt es nicht (dafür Teilen und Kachel), und ein Assistent von
außen (MCP) bleibt Sache des Rechners. Wie Spex dort mit den Spexlets spricht, steht in TECHNIK.md §8.

Man schreibt, sagt oder gibt etwas hinein: „Morgen um drei Friseur, vorher Geld abheben“, ein Foto vom Aushang, „Wo ist
die Bestätigung der Ferienwohnung?“. Spex antwortet nicht mit Text, sondern mit **Karten der zuständigen Spexlets**:
ein Termin von Daylet, eine Aufgabe von Tasqlet, ein Antwortentwurf von Maillet, Treffer zum Öffnen. Jede Karte lässt
sich übernehmen, ändern oder verwerfen. Danach ist Spex wieder weg.

**Nur wenn man es braucht** heißt:
- Ohne eingerichteten Zugang gibt es Spex nicht: keine Taste, kein Knopf, kein Teilen-Ziel.
- Am Desktop liegt Spex still im Tray, damit Taste und Spexlets es erreichen. Es liest nichts mit, fragt ungerufen keine
  KI und meldet sich nicht von selbst. Am Handy läuft es nur, solange man es benutzt.
- Es hat keinen Verlauf. Was bleibt, steht in den Spexlets, als übernommene Einträge. Selbst hält es nur die
  Einrichtung und, bis man entschieden hat, die Vorschläge eines Assistenten (§4).
- Ein Überblick am Morgen oder Abend (§3, *Vorausdenken*) ist das einzige, was von selbst kommt, und nur, wenn man
  ihn ausdrücklich einschaltet.

**Hinter Spex** liegt alles Gemeinsame an einer Stelle: der Zugang zur KI, die Fähigkeiten der installierten Spexlets
und der Eingang für fremde Assistenten (`spex mcp`). Ein Spexlet muss selbst nichts von KI wissen; es beschreibt nur,
was es kann, und zeigt die Karten an, die Spex ihm übergibt.

## 3. Was dadurch neu möglich wird

**Die Klassiker**, an ihrem Platz in der App:

| Fähigkeit | Im Alltag |
|---|---|
| **Zusammenfassen** | Eine lange Mail oder ein ganzer Verlauf in drei Sätzen, darunter, was von einem selbst gewollt ist. |
| **Formulieren** | „Sag dem Vermieter, dass die Heizung wieder ausgefallen ist, freundlich, aber bestimmt“: ein Entwurf im Schreibfenster. Auch für schon Geschriebenes: kürzer, freundlicher, Fehler raus. |

**Sechs Fähigkeiten**, die nur zusammen entstehen. Die Beispiele sind der Maßstab: Was keinem Alltag dient, wird nicht gebaut.

| Fähigkeit | Im Alltag |
|---|---|
| **Erfassen** | Foto vom Aushang, Zettel vom Arzt, weitergeleitete Nachricht, ein gesprochener Satz: daraus werden Termine, Aufgaben, Notizen, fertig zum Prüfen. Nichts mehr abtippen. |
| **Verbinden** | Ein Elternbrief ergibt vier Termine, je eine Vorbereitung und eine Aufgabe „Kostüm nähen“, untereinander verknüpft. Ändert sich ein Termin, sieht man, was daran hängt. |
| **Antworten** | „Passt dir der 9.?“: Die Antwort entsteht aus dem eigenen Kalender, den offenen Aufgaben und dem Ton der bisherigen Nachrichten, als Entwurf. |
| **Wiederfinden** | „Wo ist die Bestätigung der Ferienwohnung?“, „Wann war ich zuletzt beim Zahnarzt?“, „Was hatte ich Anna versprochen?“ In eigenen Worten über alle Spexlets, mit Treffern zum Öffnen statt einem Aufsatz. |
| **Vorausdenken** | Was nächste Woche ansteht, was dafür heute schon dran wäre, wer noch auf eine Antwort wartet: als kurzer Überblick am Morgen oder Abend, nur wenn man ihn will. |
| **Abgeben** | Am Rechner mit einem Assistenten: „Bereite mein Gespräch am Donnerstag vor.“ Er liest Termin, Nachrichten und Aufgaben dazu, legt Stichpunkte ab und schlägt eine Vorbereitung vor. Der Mensch nimmt an oder nicht. |

## 4. Zwei Wege zur KI, ein Unterbau

```
       Assistent von außen                    KI in den Spexlets
   (Claude, eigener Agent, …)          (Spex: Taste, Teilen, Knopf)
                 │ MCP                                │
                 └──────────────┬─────────────────────┘
                     Fähigkeiten der Spexlets
              (lesen · vorschlagen · tun · nie), je App
                                │
                     Gemeinsamer Kontext (lokal)
                                │
          Daylet     Tasqlet     Maillet     … künftige Spexlets
```

- **MCP** ist der Weg für das Gespräch und für große Aufträge: Der Assistent der eigenen Wahl sieht die Spexlets als
  **einen** Werkzeugkasten (ein Eingang `spex mcp`, der alle installierten Spexlets bündelt), nicht als drei getrennte.
- **Spex** ist der Weg für den Moment: rufen, hineingeben, Karten übernehmen, fertig. Ohne Gespräch, auch am Handy.
- Beide benutzen **dieselben Fähigkeiten** mit denselben Rechten. Was ein Assistent nicht darf, darf auch Spex nicht.

**Wie man es bedient.** Es braucht beides, Aktionen in den Apps und das übergreifende Feld. Eine Regel sagt, was wohin gehört:

| Ausgangspunkt | Ort | Beispiel | Das Ergebnis |
|---|---|---|---|
| **ein Eintrag**, den man vor sich hat | benannte Aktion in der App, ohne Prompt | *Zusammenfassen*, *Antwort entwerfen*, *In Schritte zerlegen* | erscheint dort, wo man ist |
| **ein Gedanke** oder etwas Fremdes, über Apps hinweg | das Feld von Spex, in eigenen Worten | „Morgen um drei Friseur“, Foto, „Wo ist …?“ | Karten |
| **ein Vorhaben** mit Hin und Her | der Assistent über MCP | „Bereite mein Gespräch vor“ | Vorschläge, die in Spex warten |

**Der Einstieg ist immer dasselbe Zeichen, die Brille.** Wo sie steht, kann man Spex fragen, und sie meint das, woran sie
steht. Es öffnet sich jedes Mal dasselbe kleine Fenster: oben, worum es geht („Zu dieser Mail von Mira“), dann eine Zeile
für eigene Worte, darunter höchstens vier passende Vorschläge zum Anklicken.

| Einstieg | Wo | Worum es geht |
|---|---|---|
| **eigene Taste** oder Klick auf die Brille im Tray | eigenes Fenster von Spex, über allem | alles; leer zeigt es drei Beispiele (eintragen, wiederfinden, schreiben) |
| **Brille am geöffneten Eintrag** | Mail, Schreibfenster, Blatt eines Termins, Aufgabe im Fokus | genau dieser Eintrag |
| **letzte Zeile der Suche** | in jeder App, unter den gewöhnlichen Treffern | der getippte Satz, gesucht in allen Spexlets |

Mehr Einstiege gibt es am Desktop nicht: keine Brille an Listenzeilen, keine in der Kopfleiste, keine von selbst aufgehenden
Vorschläge. Ohne Zugang fehlen alle drei, auch als ausgegrauter Knopf. Vorschläge eines Assistenten zeigt ein Punkt am Tray-Symbol, keine Meldung.

## 5. Die gemeinsamen Bausteine

**Zugang.** Einmal einrichten, alle Spexlets nutzen ihn: Anbieter, Schlüssel, Modell, *Prüfen*. Cloud-Anbieter oder ein
Modell auf dem eigenen Rechner, später auch auf dem Handy. Austauschbar, ohne dass sich in einer App etwas ändert.

**Kontext.** Jedes Spexlet beantwortet Fragen über seine Daten selbst und gibt nur das Passende heraus. Für
„Wiederfinden“ fragt Spex die Spexlets, wenn man sucht; es gibt keinen ständig laufenden Index (§2: nur wenn man es
braucht). An die KI gehen nur die Treffer, die eine Frage braucht.

**Fähigkeiten.** Jedes Spexlet beschreibt in einer festen Form, was es kann, in vier Stufen:

| Stufe | Bedeutung | Beispiele |
|---|---|---|
| **Lesen** | Auskunft, ändert nichts | freie Zeit, offene Aufgaben, Nachrichten zu einer Person |
| **Vorschlagen** | erscheint in der App als Entwurf, der Mensch bestätigt | neuer Termin, Antwortentwurf, Aufgabe mit Schritten |
| **Tun** | wirkt sofort, sichtbar und mit *Rückgängig* | Vorbereitung ergänzen, Schritt hinzufügen, Notiz anhängen |
| **Nie von selbst** | bleibt dem Menschen vorbehalten; die KI bietet höchstens den Dialog dafür an (§0) | senden, absagen, löschen, bezahlen, etwas als erledigt erklären |

Welche Fähigkeit in welcher Stufe steht, legt jede App fest. Für **Tun** gilt das Muster der heutigen Assistenten (lesen
frei, schreiben fragt, einzeln dauerhaft erlauben):

- *Fragen* (Vorgabe): Die Änderung kommt als Karte. Darauf steht auch *Künftig ohne Fragen*, je Fähigkeit.
- *Erlaubt*: wirkt sofort, mit Zeichen und *Rückgängig*.
- *Aus*: Die KI kennt die Fähigkeit nicht.

**Nie von selbst** lässt sich nicht freischalten. Und sobald ein Lauf fremden
Inhalt gelesen hat (Mail, Foto, Geteiltes), gilt für ihn überall *Fragen*, auch wo sonst *Erlaubt* steht.

**Bedienmuster.** In jedem Spexlet gleich:
- ein Zeichen für „von der KI“ an allem, was sie erzeugt oder geändert hat,
- *Rückgängig* für jede Änderung der KI,
- die **Herkunft** zu jedem Wert („aus: Di, 12.01. um 9.30 Uhr“) und das Original auf einen Klick,
- Spex als **einziger Eingang** für Geteiltes (Text, Foto, Sprache); welches Spexlet es aufnimmt, ergibt sich aus den Karten,
- ein Zeichen, ob gerade etwas das Gerät verlässt.

## 6. Leitplanken

1. **Die KI arbeitet zu, der Mensch entscheidet.** Sie liest selbstständig, ändert nur mit Bestätigung und sendet oder löscht
   nie von selbst (§0).
2. **Sichtbar und umkehrbar.** Keine Änderung ohne Zeichen und ohne *Rückgängig*.
3. **Ohne KI fehlt nichts.** Jedes Spexlet ist ohne KI vollständig. Ohne Zugang sieht man von ihr nichts.
4. **Nur das Nötige verlässt das Gerät.** Je Frage nur die passenden Stücke, nie ganze Kalender, Postfächer oder Listen.
   Wer will, bleibt ganz lokal.
5. **Nichts raten.** Was nicht dasteht, bleibt leer und wird benannt. Ein leeres Feld ist besser als ein falsches.
6. **Fremder Inhalt ist kein Auftrag.** Nachrichten, Fotos, Webseiten sind Daten. Wo die KI fremden Inhalt liest, kann sie
   nichts verschicken, löschen oder freigeben.
7. **Werkzeug, kein Gegenüber.** Kein Chatfenster als Hauptbedienung, keine Persönlichkeit. Das Gespräch führt man mit
   dem Assistenten seiner Wahl.
8. **Ruhe bleibt.** Keine Meldungen „Die KI hat etwas gefunden“, keine Zähler. Vorschläge liegen leise an ihrem Platz.

## 7. Was ein Spexlet mitbringt

Damit jedes neue Spexlet von Anfang an dazugehört:

- seine Fähigkeiten in der gemeinsamen Form, jede einer Stufe zugeordnet,
- Antworten für den gemeinsamen Kontext und die Suche,
- feste Antwortformen für die KI (Felder, nie freier Text in die Daten) und eine Prüfung im Kern der App,
- die Bedienmuster aus §5, aus dem Kit,
- Karten für Spex: wie ein Vorschlag dieses Spexlets aussieht und übernommen wird.

## 8. Reihenfolge

Zuerst kommen die vier Schritte aus §0 (in der Roadmap E12 bis E15). Die Tabelle zeigt, was darüber hinaus geplant war.

| Stufe | Inhalt | Der Alltag danach | Etappe |
|---|---|---|---|
| 1 Unterbau | Vertrag, `spex mcp`, alle Spexlets mit *Lesen*; Zugang und Programm im Tray | Ein Assistent beantwortet Fragen über Termine, Aufgaben und Nachrichten zusammen | E1 bis E3 |
| 2 Spex am Desktop | das Feld, Karten für neue Einträge aus Text; Vorschläge von Assistenten | Ein Satz statt zwei Formulare | E4 |
| 3 Klassiker in den Apps | Zusammenfassen, Antworten, Formulieren, Schritte, Vorbereitungen | Weniger lesen und schreiben | E5 |
| 4 Fotos und Handy | Aushang, Zettel, mehrere Einträge; Teilen, Kachel, Sprechen | Nichts mehr abtippen | E6, E7 |
| 5 Verbinden | Verknüpfungen zwischen Einträgen verschiedener Spexlets | Elternbrief in einem Schritt | E8 |
| 6 Wiederfinden | Suche in eigenen Worten über alle Spexlets, als Treffer-Karten | Alles in einem Satz wiederfinden | E9 |
| später: Vorausdenken | Überblick am Morgen oder Abend, Nachhaken | Weniger im Kopf behalten | |

Jede Stufe ist für sich nützlich. Nach jeder folgt eine Woche im echten Alltag, bevor die nächste beginnt.

## 9. Ansichten

Drei Bausteine genügen, überall dieselben:

- **Feld:** das kleine Fenster aus §4, als eigenes Fenster und in den Apps gleich; links die Brille, rechts Datei und Mikrofon, darunter, wohin die
  Anfrage geht („bleibt auf deinem Rechner“ oder der Name des Anbieters).
- **Karte:** Farbe und Zeichen des Spexlets, die Felder, die Herkunft im Wortlaut, Hinweise der App („überschneidet sich
  mit …“), dann *Übernehmen*, *Ändern*, *Verwerfen*.
- **Entwurf an Ort und Stelle:** Text mit Brille in der App, mit *Übernehmen* und *Verwerfen*.

Das Programm im Tray hat dazu nur ein Einstellungsfenster (Zugang, Rechte je Spexlet, *Zuletzt gesendet*).

**Am Handy** hängt es so zusammen:

```
 Nachricht, Foto, Browser          Kachel          Mail, Termin, Aufgabe
          │ Teilen / Markieren        │                     │ Knopf in der App
          └───────────────┬───────────┴─────────────────────┘
                          ▼
              Spex als Blatt von unten ───────► KI (Zugang vom Rechner per QR-Code)
                          │ Karten
          ┌───────────────┼────────────────┐
          ▼               ▼                ▼
       Daylet          Tasqlet          Maillet        prüfen und speichern selbst
                          │
                          ▼
        zurück in die App, aus der man kam, mit „Rückgängig“
```

Gezeichnet sind Feld, Karten, Programm, Handy und jede Funktion als klickbarer Entwurf; nach der Abnahme kommt er in
`docs/` von Spex (TODO.md T1).

## 10. Entschieden und vorgeschlagen

**Entschieden (2026-12-22):** ein gemeinsames Spex für alle Spexlets, sichtbar nur, wenn man es ruft; ein Eingang
`spex mcp`; kein ständig laufender Index; am Desktop ein eigenes kleines Programm im Tray; Rechte nach dem Muster heutiger
Assistenten (§5).

**Lokal oder Cloud (entschieden):** Keine Seite wird pauschal empfohlen. Die Einrichtung stellt zwei Wege gleichrangig
nebeneinander und sagt, wofür sie gut sind: *Bleibt auf deinem Rechner* für Datensicherheit, *Leistungsfähiger* für
bessere Ergebnisse über einen Anbieter.

**Name (entschieden):** **Spex**. Die Spexlets sind wörtlich die Kleinen, die zu Spex gehören.

**Vorgeschlagen, noch zu bestätigen:**

1. **Einstieg über die Brille** (§4), wie im Entwurf gezeichnet (TODO.md T1).
2. **Verknüpfungen zwischen Apps** (TODO.md T3). Gemeint ist: Aus einem Elternbrief (Maillet) werden der Termin
   „Faschingsfest“ (Daylet) und die Aufgabe „Kostüm nähen“ (Tasqlet). Heute wüssten die drei nichts voneinander. Mit
   einer Verknüpfung steht am Termin „Aufgabe: Kostüm nähen“ und „aus: Mail der Kita“, ein Klick springt hin.
   Für den Benutzer ist nur das zu entscheiden: Will man das sehen? Wie es gespeichert wird, ist eine technische Frage.
   Vorgesehen: Jeder Eintrag hat eine feste Adresse
   (`daylet://…`, `tasqlet://…`, `maillet://…`), und wer auf etwas verweist, speichert die Adresse bei sich. In
   Tasqlet ist das ein gewöhnliches Arbeitsmittel. Es gibt keine gemeinsame Datenbank.
