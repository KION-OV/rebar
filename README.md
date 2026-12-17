# KIONOV.rebar

**Bewehrungsplanung** · Entwicklungsstand 0.1.0

Bügel für einen geraden Rechteckträger verlegen und dieselben Positionen im räumlichen Modell, im Schnitt und im Listenauszug prüfen.

[Arbeitsablauf](#ausprobieren) · [Produktziel](docs/Produkt.md) · [Websitetext](docs/Website.md) · [Arbeitspakete](docs/Arbeitspakete.md) · [Design](docs/Design.md) · [PLAN und Astra](docs/Anbindung.md)

![Bügelverlegung in der Windows-Anwendung KIONOV.rebar mit dem synthetischen Teststand](docs/Verlegung.png)

## Starten

Benötigt werden ein aktuelles stabiles Rust mit Cargo, ein C-Compiler für das mitgelieferte SQLite und eine grafische Umgebung mit OpenGL. Unter Windows ist eine vollständige MSVC- oder GNU-Werkzeugkette möglich. Unter Linux sind die Entwicklungsdateien der verwendeten X11- oder Wayland-Umgebung nötig.

```sh
git clone https://github.com/KION-OV/rebar.git
cd rebar
cargo run --locked
```

Der erste Build kann Pakete von crates.io laden. Mit vorhandenem Cargo-Cache lässt sich `--offline` ergänzen. Das Programm startet direkt mit Beispieldaten. Ein weiterer Checkout, ein Server und ein API-Schlüssel sind für diesen Stand entbehrlich.

## Ausprobieren

Der Start öffnet [UZ-04 im Testprojekt P27](beispiele/Feld.json). Der 6 m lange Träger und sein Querschnitt von 300 × 550 mm stammen aus dem synthetischen PLAN-Modell. Deckung, Längsstäbe, Auflagerbügel, Freigaben und Bemessung sind ergänzte Testdaten.

1. Vergleiche **Entwurf** und **Vorschau** zwischen 1.200 und 4.800 mm. Aus 21 Bügeln werden bei exakt 15 cm 25 Bügel mit 24 Abständen. Die vier Auflagerbügel bleiben stehen.
2. Setze das Ende auf 4.850 mm. Astra meldet 50 mm Rest. Nur **Höchstens** erlaubt eine gleichmäßige Aufteilung mit ganzen Millimetern. Probiere auch 6.001 mm und eine Eingabe ohne Einheit. Korrigiere beides mit **STRUCT-Vorgabe**.
3. Unter **Vorgabe** eine Innenachse bei 2.400 mm fixieren oder die Bügel 26 mm seitlich verschieben. Der Schnitt zeigt den Konflikt mit L-01 und L-03. Korrigiere die Verschiebung auf 0 mm.
4. Übernimm die Vorschau bei Astra lokal. Unter **Auszug** öffnet B-12 alle Feldbügel im Modell, eine einzelne Achse öffnet den Schnitt. Strg+Z stellt die vorige Verteilung wieder her. Nach erneutem Laden lässt sich der vorige Stand als Vorschau aufrufen.
5. **PLAN-Prüfentwurf speichern** schreibt eine lokale JSON-Datei in den gewählten Ordner. Strg+S sichert separat den bearbeitbaren Fachentwurf.

**Entwicklungsgrenze**

Die Anwendung teilt eine Strecke geometrisch. Sie bestimmt weder Bewehrungsbedarf noch zulässige Abstände und erstellt keine freigegebene Biegeliste.

Astra verwendet hier lokale Regeln. Vorschläge lassen sich prüfen, übernehmen und zurücknehmen. Ein KI-Dienst ist noch nicht angebunden. Der [Produktentwurf](docs/Produkt.md) beschreibt den geplanten Ausbau.

## Mit einem PLAN-Projekt arbeiten

Ziehe eine .kplan-Datei im Format 2 ins Fenster oder öffne sie über **Strg+O**. Beim Projektwechsel wird der gespeicherte Modellstand geprüft. In der Objektliste kannst du nach Art oder Kennung filtern, im Grundriss das Geschoss wechseln, zoomen und Bauteile auswählen. Unter **Projektstand** findest du „Bauteilbezug für die Detailplanung“. Ein Klick auf den Geschossnamen öffnet die entsprechende Ebene.

- **Strg+K** sucht Bereiche und Bauteile. Pfeiltasten wechseln den Treffer. Eingabe öffnet ihn, Esc führt zurück.
- **Strg+S** schreibt den Entwurf in eine neue JSON-Datei. Ein bestehender Dateiname wird abgewiesen. Zum Wiederöffnen zuerst denselben PLAN-Stand laden.
- **Strg+Z** und **Strg+Y** nehmen Änderungen zurück oder wiederholen sie. Im Textfeld gilt die lokale Textbearbeitung.
- **F1** öffnet die Hilfe. Bei schmalem Fenster liegen Auswahl und Astra unter **Details**.

Beispieldaten und reale Projekte bleiben getrennt. Der Import erschließt die gespeicherten Zeichenobjekte. Er liefert noch keine vollständige semantische Übergabe zwischen den Programmen.

## Entwickeln und prüfen

```sh
cargo fmt --all -- --check
cargo test --locked
cargo build --locked
cargo run --locked -- --check
cargo run --locked -- --check "Projekt.kplan"
cargo run --locked -- --capture Sichtprobe.png --size 1440x900
cargo run --locked -- --grat
```

`--check` gibt lokal eine JSON-Zusammenfassung aus. Bei echten Projekten kann sie Projektangaben enthalten. Für Screenshots einen freien Dateinamen wählen. `--grat` zeigt den App-Rahmen ohne zweite Wortmarke. Eine Integration in die Systemleiste wird dadurch nicht simuliert.

**Fachauftrag öffnen**

Über **Öffnen → Auftrag oder Fachentwurf** den PLAN-Auftrag laden. Für echte Projekte wird das passende lokale [Fachpaket](docs/Anbindung.md) benötigt. Ohne bestätigte Zuordnung bleibt die Modellansicht verfügbar.

Die [Entwicklungsanleitung](docs/Entwicklung.md) beschreibt die Codebereiche, den optionalen Windows-Build und die Testdaten. [Design.html](docs/Design.html) nach dem Klonen direkt im Browser öffnen. Die Galerie enthält den laufenden Arbeitsplatz und 2 Entwurfsansichten. Die Anzeige auf GitHub funktioniert über [Design.md](docs/Design.md).

Internes KIONOV-Projekt. Die mitgelieferten Schriften und Symbole behalten ihre jeweiligen [Lizenzhinweise](assets/).
