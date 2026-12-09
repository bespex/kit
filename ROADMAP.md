# ROADMAP: kit

<!-- Status: [ ] offen, [~] in Arbeit, [x] erledigt. Etappen in Reihenfolge der Umsetzung. -->

Ziel: Was mehrere be-spex-Apps teilen (Farbthemen, Stile, Rahmen der Tray-Apps, Desktop-Helfer, gemeinsame Dokumente), liegt im Kit und wird von den Apps genutzt.
Grundsatz: Ins Kit kommt nur, was mindestens zwei Apps wirklich nutzen. Nicht gebaut werden: geteilter i18n-Code, eine MCP-Bibliothek, gemeinsame Popover-Logik oder -Komponente, ein Rahmen für Einstellungsseiten. Gemeinsam sind dagegen Aufbau und Bedienung der Tray-Fenster (K9), als Beschreibung und CSS-Bausteine ohne JavaScript.
Stand: 2026-11-27

## K1–K4: Farbthemen und Stile (`themes/` 0.1.0)
Status: erledigt
Ergebnis: `themes/` 0.1.0 mit Themen aus wenigen Farben abgeleitet (K1), Stilachsen (K2), Prüfung (K3) und `<sx-appearance>` (K4) samt Galerie, beschrieben in `themes/README.md`, getaggt als `themes-v0.1.0`. Erster Nutzer ist Tasqlet (D38) über den Git-Tag.

## K5: Umstellung der übrigen Apps
Status: in Arbeit
Ziel: Alle Apps nutzen den Satz aus `themes/` statt eigener Themen.
Voraussetzung: K1–K4

- [~] U1 CodeDeck: gebaut 2026-11-25 (CodeDeck `docs/STYLING.md`, Stand-Zeile): Rollen `--sx-*`, eigene Stufen `--cd-*`, Achsen Form, Gliederung, Farbigkeit, Effekte; „Ereignisse“ bleibt CodeDecks Einstellung; alte Themes übersetzt. (in Arbeit: Abnahme am Desktop)
- [x] U2 Qiew: gebaut und am Desktop abgenommen 2026-12-09, veröffentlicht mit den Releases vom selben Tag (Qiew `packages/frame`, `base.css` und `views.ts`): `sx.css` statt der vier Blöcke, App-CSS liest nur Rollen (`--x-*` → `code-*`), eigene Stufen `--q-*`; nur das Farbthema, Stil fest `calm`; Auswahl als Kacheln im Palettenmenü; `soft-light` → `paper`, `soft-dark` → `graphite`, `nord` → `fjord`; trisq ohne Wahl, Hyqe und Trisq färben die Toolbar nach der Seite. Shoqe wählt das Theme der Folien zusätzlich selbst (`theme:` im Vortrag).
- [~] U3 Tasqlet: gebaut 2026-11-25 (Tasqlet D38). (in Arbeit: Abnahme am Desktop)
- [~] U4 Maillet: gebaut 2026-11-25 (Maillet `DESIGN.md` 5.9): `dist/kit` als Kopie (`tools/update-kit.sh <tag>`), `dist/look.js` für alle vier Fenster, Auswahl unter General → Appearance, `appearance` in `config.json`, Achsen Form, Gliederung, Leisten; Mond-Knopf entfallen, alte Wahl hell/dunkel übernommen. (in Arbeit: Abnahme am Desktop)

Prüfung: Jede App ist in allen Themen lesbar und am Desktop abgenommen; jede Qiew-App in allen Themen lesbar, trisq bleibt ohne Wahl.

## K9: Rahmen der Tray-Apps (`docs/popover.md` und `ui/`)
Status: in Arbeit
Ziel: Maillet und Tasqlet wirken wie aus einer Produktfamilie, ohne dass man sie verwechselt: gleicher Rahmen, gleiche Bausteine, gleiche Abläufe und Tasten; der Inhalt dazwischen bleibt je App eigen (Maillet Kartenraster, Tasqlet Schnelleingabe, Arbeitskarte, Queue). Farben und Themen sind nicht betroffen. Eine spätere Tray-App bekommt den Rahmen gleich mit.
Voraussetzung: keine (entschieden mit dem Nutzer am 2026-11-26; Entwürfe in `.scratch/popover/`)

- [ ] `docs/popover.md` schreiben, der Vertrag für jede Tray-App:
  - **Fensterform:** Einstellung „Öffnen als“, *Popover am Symbol* oder *Seitenleiste*. Die Wahl gilt immer, gleich ob Tray-Klick oder globale Taste. Vorgabe: Popover.
    - **Popover:** 700 px breit, am Symbol. Die Höhe darf von der Grundhöhe 680 px abweichen, wenn der Inhalt es rechtfertigt, auch dynamisch nach Inhalt, aber in festen Grenzen (Unter- und Obergrenze legt das Dokument fest, nie größer als die Arbeitsfläche). Blendet bei Fokusverlust aus, außer angeheftet oder bei offenem Einstellungsfenster.
    - **Seitenleiste:** 700 px breit, volle Höhe der Arbeitsfläche, am Rand der Bildschirmhälfte mit dem Tray-Symbol. Einstellung „Seite“: automatisch, links, rechts; ohne bekannte Lage (Wayland, erster Start über die Taste) die zuletzt bekannte, sonst rechts. Bleibt bei Fokusverlust stehen, liegt aber nur angeheftet über anderen Fenstern; Tray-Klick oder Taste holen eine verdeckte Seitenleiste nach vorn und blenden erst eine vorne liegende aus. Eine angeheftete Seitenleiste blendet die Taste nie aus, sie holt sie nur mit dem Fokus nach vorn.
  - **Kopfleiste** (48 px): App-Symbol links, Reiter mit Zahl, rechts Suche · Anheften · Einstellungen in dieser Reihenfolge. Reiter dürfen aus Daten der App entstehen (Maillet: je Postfach einer); zu lange Namen werden gekürzt. Kein Schließen-Knopf; Esc, Klick daneben, Tray-Klick oder Taste blenden aus. Anheften (📌) haben beide Apps, in beiden Formen: Das Popover bleibt dann offen, die Seitenleiste im Vordergrund.
  - **Statusleiste** (30 px): links der Zustand der App in einem Satz, ein Klick zeigt Details; in der Mitte höchstens eine Aktion als Link; rechts „Esc blendet aus“.
  - **Hinweis-Banner** unter der Kopfleiste für Zustände, die Handeln brauchen, mit einer Aktion; kein Popup. **Rückmeldung** mittig über der Statusleiste mit „Rückgängig“, danach `Strg+Z`.
  - **Suche** als eigene Seite (⌕ oder `Strg+F`, Feld oben, Treffer darunter, Esc zurück).
  - **Details:** oben eine Aktionsleiste (Hauptaktion links als gefüllter Knopf, weitere daneben, Markierungen rechts), darunter der Inhalt, Esc zurück. Breit: im Popover in die Bildschirmmitte (Größen wie Tasqlet D34), in der Seitenleiste vom Rand zur Mitte hin.
  - **Bausteine:** Abschnittskopf (Symbol, Name, Zahl, rechts Filterchips oder eine Aktion), Karte, betonte Karte (`.sx-emphasis`, Hauptknopf rechts oben), Zeile, Chip, Pille, runde Hauptaktion, Symbolknopf, Aktionsknopf mit Text, Toast, Banner, Statusleiste.
  - **Abläufe:** Werkzeuge erscheinen nur an der gewählten oder überfahrenen Karte/Zeile; die Hauptaktion ist ein runder Knopf rechts außen; weitere Aktionen links daneben in der Reihenfolge Weitergeben, Umwandeln, Ablegen, der Rest unter `…`. Erledigtes geht sofort weg, mit Rückgängig.
  - **Einstellungsfenster** (820 × 720, eigenes Fenster, das Popover bleibt offen und übernimmt Änderungen sofort): links die Navigation mit App-Symbol, Namen und „Einstellungen“, darunter die Bereiche (Allgemein und Theme zuerst), unten optional Aktionen der App; rechts Seitentitel und je Einstellung eine Karte: Titel links, kurzes Bedienelement (Knopfreihe, Schalter, kurzes Feld) rechts daneben, Erklärung darunter, Längeres (Listen, Eingabezeilen) unter der Erklärung. Für zwei bis vier Möglichkeiten eine Knopfreihe, kein natives Auswahlfeld. Gebaut in Maillet und Tasqlet (2026-11-26).
    **Kein sichtbarer Aufbau:** Das Fenster (wie jedes Nebenfenster, z. B. „Über“) wird unsichtbar gebaut und zeigt sich erst, wenn Übersetzung und erster Bereich mit seinen Daten fertig sind: Die Seite ruft dann das Kommando `window_ready`, das das Fenster einmal zeigt und fokussiert (`reveal`). Meldet sie sich nicht, zeigt Rust es nach `READY_TIMEOUT_MS` = 1500 ms trotzdem. Daten für den ersten Bereich parallel laden; ohne Einrichtung gleich den passenden Bereich öffnen statt nachträglich zu springen. Das unsichtbare Fenster zählt als „öffnet gerade“, damit das Popover offen bleibt. Gebaut in Maillet (2026-11-26); Namen gleich halten, damit der Code später ins Crate (K6) wandert.
  - **Tasten:** `Strg+1…n` (die sichtbaren Reiter von links) und `Strg+Tab` (`⇧` zurück) wechseln die Reiter, `Strg+F` Suche, `Strg+Z` rückgängig, Pfeile, `Pos1`, `Ende` wählen aus, `⏎` öffnet (an der betonten Karte: Hauptaktion), `Esc` schließt stufenweise (Menü, Details, Suche, Fenster). App-eigene Tasten bleiben.
- [ ] `ui/` (`@bespex/ui`, Tags `ui-v…`) bauen und als `ui-v0.1.0` taggen: `sx-ui.css` mit den Bausteinen als Klassen über den Rollen `--sx-*`, ohne JavaScript, dazu eine Galerie-Seite. Tasqlet bindet es über den Git-Tag ein, Maillet kopiert es wie `dist/kit` (`tools/update-kit.sh` erweitern). Das Fensterverhalten folgt später im Crate (K6).
- [ ] Tasqlet 2.8 auf `@bespex/ui` umstellen.
- [ ] Maillet P1 und P2 umsetzen (`../Maillet/ROADMAP.md`).

Prüfung: Beide Apps nutzen `@bespex/ui`; beide nacheinander öffnen, jeden Ablauf einmal mit Tastatur und einmal mit Maus, in Popover und Seitenleiste, mit dem Tray links und rechts.

## K7: Gemeinsame Dokumente
Status: offen
Ziel: Schnittstellen, MCP und Begriffe zwischen den Apps sind einmal beschrieben.
Voraussetzung: `docs/interop.md` mit der ersten Übergabe (Tasqlet 3.4), `docs/mcp.md` mit Tasqlets MCP-Server (Tasqlet-Plan 2.7)

- [ ] `docs/interop.md`:
  - Kommandozeilen als Vertrag, mit `--json`; zuerst `tasqlet add "…" --link …`.
  - URL-Schemata über `x-scheme-handler` in der `.desktop`-Datei: `maillet://message/<id>`, `tasqlet://item/<id>`. Ein Chip in Tasqlet öffnet die Mail in Maillet.
  - Erkennen, ob eine App installiert ist; „An Tasqlet“ erscheint nur dann.
  - Richtung: Eine Mail wird in Tasqlet zur Quelle einer Aufgabe, die Aufgabe lebt dann in Tasqlet. Rückweg und Kopplung später.
- [ ] `docs/mcp.md` nach dem Vorbild von Tasqlet 2.7: Unterbefehl `<app> mcp` über stdio als Client des App-Sockets, ohne laufende App direkt auf den Dateien; die KI sieht nur, was der Nutzer ausgewählt hat (Tasqlet: die Aufgabe im Fokus); Schreibwerkzeuge nur auf Wunsch, mit ID-Prüfung; jede KI-Änderung sichtbar und rückgängig zu machen (Tasqlet D50); getrennte Server je App.
- [ ] `docs/glossary.md`: Begriff, de, en, Bedeutung, App. Erste Einträge: Farbthema, Stil, Tray, Einstellungen, Aufgabe und Idee (Tasqlet), **Vorgang** (Maillet: eine Mail, die noch Arbeit braucht; ersetzt dort „Task“, die Ordner `Tasks/…` werden umbenannt).

Prüfung: Die drei Dokumente liegen in `docs/`, die betroffenen Apps verweisen darauf.

## K6: Crate `bespex-desktop`
Status: offen
Ziel: Dünne Helfer statt eines Rahmens; die App baut Menü und Verhalten weiter selbst. Nicht im Crate: Menüs, globale Tastenkürzel (Tauri-Plugin genügt).
Voraussetzung: K9 (Fensterform)

- [ ] **Tray:** ksni-Gerüst, Icons in den Größen des Protokolls (`rgba_to_argb`, Verkleinern), die Zustandsmarken nach `../GESTALTUNG.md` §8 an genau einer Stelle (Zahl-Pille, Zustandspunkt, Tasse), Prüfung auf einen Tray-Host, Rückfall ohne Host (GNOME ohne Erweiterung). Heute dreifach in Tasqlet `tray.rs`, CodeDeck `tray.rs`/`icon.rs`, Maillet `app/tray.rs`.
- [ ] **Plattform:** X11 oder Wayland, Desktop, Fenster nach vorn holen unter X11 (Tasqlet/CodeDeck `platform.rs`, CodeDeck `window.rs`).
- [ ] **Einzelinstanz und Socket:** `$XDG_RUNTIME_DIR/bespex/<app>.sock`, Protokoll aus `docs/interop.md` (Tasqlet `instance.rs`, CodeDeck `hub.rs`).
- [ ] **Konfiguration:** `~/.config/<app>/`, atomar schreiben, Migration alter Formate.
- [ ] **Autostart** (Tasqlet, CodeDeck).
- [ ] **MCP:** den App-neutralen Teil aus Tasqlet übernehmen (stdio-Server mit `rmcp`, Werkzeuge als Tabelle, Weg über den Socket, sonst direkt), sobald Maillet einen MCP-Server bekommt.
- [ ] **Fensterform** nach K9: Popover am Symbol oder Seitenleiste, Seite des Trays erkennen und merken, Ausblenden bei Fokusverlust, Anheften, Höhe nach Inhalt in Grenzen, breite Details (heute Maillet `app/windows.rs`, Tasqlet `popover.rs`).

Prüfung: Tasqlet, CodeDeck und Maillet nutzen das Crate; ihr Tray-Code schrumpft auf Zustand und Menü; Abnahme auf Cinnamon (X11), KDE (Wayland), GNOME mit und ohne AppIndicator-Erweiterung.

## K8: Paletten überarbeiten (am Ende)
Status: in Arbeit
Ziel: Ein eigener, angemessener Satz statt des aus dem Bestand übernommenen (CodeDeck, Tasqlet, Qiew). Themen dürfen wegfallen, zusammengelegt oder neu entworfen werden, Werte dürfen sich ändern.
Voraussetzung: K5 (Apps umgestellt)

- [~] **Genau 12 Farbthemen** (in der Auswahl 4 breit, 3 hoch; heute 12 plus „Automatisch“), klar verschieden, je eins hell und dunkel als Grundlage, dazu Charaktere mit eigener Rolle im Satz. Ob „Automatisch“ eine Kachel bleibt oder anders gewählt wird, gehört dazu. (in Arbeit: Stand 2026-11-26 unten)
  - Behalten: Papier, Graphit, Fjord, Wald, Mond, Eleganz.
  - Entfernt: Sepia (→ Papier), Kontrast (→ Graphit), Salbei (→ Tinte; zu viel Pastellgrün), Neon (→ Studio).
  - Neu: Frost (kühles Hell, Gegenstück zu Fjord), Tinte (neutrales Weiß, Tintenblau; vorher war kein helles Thema neutral), **Studio** (edles dunkles Thema, dessen Mitte sich klar von den Leisten absetzt: fast schwarze Leisten und Spalten, schiefergraues Deck, Champagnergold).
  - Überarbeitet: Bunt (neutrale Fläche, Mint/Himmelblau/Koralle/Sonnengelb statt Lila, `areaBoost` = 2), Terminal (Phosphorgrün, ANSI-Farben).
  - Reihenfolge: Automatisch, Papier, Frost, Tinte, Bunt, dann die sieben dunklen. Das Feld `shadow` bleibt für künftige Themen.
- [~] **Drei Stile** plus „Eigener“, damit sie in eine Zeile passen (Entscheidung des Nutzers 2026-11-25). (in Arbeit: Abnahme der neuen Bühne)
  - Werkzeug und Ruhig bleiben, Plastisch entfällt (→ Ruhig).
  - Bühne neu: rund, Linien, Leisten kontrastiert, Hervorhebung Bühne, normal, farbig, Effekte dezent; vorher verwischten Flächen, reiche Effekte und auslaufende Bereiche die Grenzen der Ansichten in CodeDeck.
  - Regler für „Eigener“: zwei Achsen je Zeile.
- [x] Wegfallende IDs bildet `normalize` auf das nächstliegende Thema ab, damit gespeicherte Wahlen der Apps weiter gelten (`RETIRED` in `apply.ts`).
- [ ] Jedes Thema besteht die Prüfung mit jedem Stil.
- [ ] Abnahme gemeinsam mit dem Nutzer an der Galerie, in jedem Stil.

Prüfung: 12 Themen und drei Stile plus „Eigener“ bestehen die Prüfung; Abnahme an der Galerie in jedem Stil.
