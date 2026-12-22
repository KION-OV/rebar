# KIONOV.rebar

[PLAN-Modell in 3D öffnen, schneiden und messen](docs/Ansicht3D.md)

**Bewehrungsplanung** · Entwicklungsstand 0.1.0

Bewehrung für Träger, Stützen, Platten, Wände und rechteckige Einzelfundamente planen. Die Fachentwürfe bleiben an die PLAN-Revision gebunden. Die Bemessung verwendet die erste Eurocode-Generation. Offene Nachweise und die Geltung der nationalen Regeln sind vor einer Nutzung im Bauprojekt zu klären.

Unter [Stützen](docs/Stuetzenkorb.md) einen bestätigten STRUCT-Stand importieren oder einen eigenen Bewehrungskorb eingeben. `kionov-rebar Projekt.kplan --entwurf Bewehrung.json --stuetzenplan Stuetzenplan.html` gibt den aktuellen Stützenplan aus. Für JSON, CSV und DXF die entsprechende Dateiendung wählen.

Die [Querkraft- und Torsionsprüfung](docs/Korbquer.md) verwendet die tatsächlichen Bügel und die gemeinsamen Schnittgrößen jeder Stütze.

Für [Spannstahl und Ankerzonen](docs/Spannstahl.md) den STRUCT-Spannbetonbericht einlesen und die Verankerung, Spaltzugbewehrung und Spanngliedführung gemeinsam prüfen.

Die [Wandanschlüsse](docs/Wandanschluss.md) ergänzen die Verlegung um Steckbügel, S-Haken, Eckstäbe und Diagonalen.

Für [Zugbänder und Knoten](docs/Zugband.md) das durchgerechnete Stabwerk aus STRUCT einlesen und die Bewehrung an Konsolen und Stürzen verlegen. Der Zugbandplan enthält Ansichten, Masse und Positionslisten.

Für den [Wandabgleich](docs/Wandabgleich.md) die Schale aus dem STRUCT-Gesamtmodell importieren und den Wandabschnitt wählen. REBAR prüft die horizontalen und vertikalen Stäbe beider Seiten, die Ausschnitte an Öffnungen und die Querabstützung.

Für [Plattenverformungen](docs/Plattenverformung.md) lassen sich in der Fläche durchgehende Streifen beider Bewehrungsrichtungen auswerten. Ein Streifen über einer Öffnung bleibt mit Begründung offen.

Für [Fundamente](docs/Fundament.md) stehen der Import aus STRUCT, die Eingabe am Bauteil und ein eigener Plan zur Verfügung. Mit `kionov-rebar Projekt.kplan --entwurf Bewehrung.json --fundamentplan Fundamentplan.html` lässt sich ein bestätigter Rechenstand auch als HTML oder mit der Endung `.json` als Datensatz ausgeben. Die [Schubfuge nach Abschnitt 6.2.5](docs/Schubfuge.md) gehört zur Trägereingabe.

[Arbeitsablauf](#ausprobieren) · [Produktziel](docs/Produkt.md) · [Websitetext](docs/Website.md) · [Arbeitspakete](docs/Arbeitspakete.md) · [Design](docs/Design.md) · [PLAN und Astra](docs/Anbindung.md)

![Bügelverlegung in der Windows-Anwendung KIONOV.rebar mit dem synthetischen Teststand](docs/Verlegung.png)

## Starten

Benötigt werden ein aktuelles stabiles Rust mit Cargo, ein C-Compiler für das mitgelieferte SQLite und eine grafische Umgebung mit OpenGL. Unter Windows ist eine vollständige MSVC- oder GNU-Werkzeugkette möglich. Unter Linux sind die Entwicklungsdateien der verwendeten X11- oder Wayland-Umgebung nötig.

```sh
git clone https://github.com/KION-OV/rebar.git
cd rebar
cargo run --locked
```

Der erste Build kann Pakete von crates.io laden. Mit vorhandenem Cargo-Cache lässt sich `--offline` ergänzen. Das Programm startet mit einem leeren lokalen Projekt. Mit --beispiel öffnet sich das synthetische Projekt P27. Ein weiterer Checkout, ein Server und ein API-Schlüssel sind für diesen Stand entbehrlich.

## Eigene Projekte

1. Gib den Projektnamen ein und wähle **+ Träger**. Gib beide Achspunkte, Höhenlage, Rechteckquerschnitt und sechs Deckungsmaße in Millimetern an. Bei einer PLAN-Datei wählst du stattdessen eine Linie im Grundriss und öffnest die Auswahl in der Bewehrung.
2. Erfasse die Längsstäbe zeilenweise mit Kennung, X ab links, Y ab oben und Durchmesser. Ergänze gegebenenfalls gesperrte Abschnitte mit Kennung und Achsgrenzen. Die Fachplanung liefert die Bewehrungsvorgabe einschließlich Abstand und Einheit. Unter **Endhaken geometrisch festlegen** die Hakenlage, den Abstand der Bogenanfänge und pro Ende den Winkel, Achsradius und geraden Schenkel eingeben. Eine ältere Nettozugabe genügt nicht für die Ausgabe.
3. Übernimm den Träger. Unter **Vorgabe** kannst du Achsen fixieren und die Bügelform ändern. Astra prüft die Vorschau. **Lokal übernehmen** schreibt die Verteilung in den Entwurf. **Träger bearbeiten** öffnet die lokal erfasste Grundlage erneut. Strg+Z nimmt Änderungen zurück.
4. Lege weitere Träger an. Wechsle über die Trägerauswahl, Suche oder den Grundriss. **Ausgabe** erzeugt für die Auswahl oder alle Träger eine druckbare HTML-Datei mit Schnitt, Ansicht, Biegeliste und Positionen oder eine CSV je Bügel. Öffne die HTML-Datei lokal und drucke sie bei Bedarf als PDF. Ausgaben sind Prüfunterlagen ohne Tragwerks- oder Fertigungsfreigabe.
5. Strg+S sichert auch unvollständige Formulare unter einem neuen Namen. Eigene JSON-Projekte öffnen direkt über **Öffnen → Projekt oder Auftrag öffnen**, per Drag-and-drop oder als Programmargument. PLAN-gebundene Entwürfe brauchen zuerst dieselbe .kplan-Datei.

## Bewehrungspläne für Deutschland und Österreich

Für Träger sind [Querschnitt, Langzeitverhalten und Zwang](docs/EC2.md), [Ermüdung](docs/Ermuedung.md), [Übergreifungsstöße](docs/Stossbereich.md) und [Dauerhaftigkeit und Deckung](docs/Deckung.md) getrennt bearbeitbar. Geometrie, Material und Anwendungsbereich müssen zur gewählten Grundlage passen. Ein Prüfprotokoll kann Unterschreitungen und offene Punkte enthalten. Diese sind vor der Weiterverwendung zu klären.

[Planblatt 1:10](docs/Massstab.html) · [Bearbeitbares Testprojekt](beispiele/Zweifeldtraeger.json)

Für eine direkte Ausgabe aller Träger aus einem lokalen Projekt verwende `kionov-rebar.exe Projekt.json --planblatt Ausgabe.html`. Die Ausgabedatei muss neu sein.

Unter **Planblatt** zuerst Land und Bundesland wählen. Regelwerk mit Ausgabe, Beton, Exposition, Planstand, Bearbeitung, Prüfperson sowie Anschluss- und Stoßdetails ergänzen. Unter **Detailprüfung** je Träger die Prüfquelle und den Anwendungsbereich bestätigen. Der [Leitfaden zur Normprüfung und Plandarstellung](docs/Normpruefung.md) erläutert die umgesetzten Vergleiche, zugrunde liegenden Ausgaben, Grenzen und offenen Fachfragen. Nur für die bestätigten Anwendungsfälle der ersten EC2-Generation einschalten. Das österreichische Profil verwendet fachlich zu bestätigende Literaturwerte. Die [deutschen Landesbestimmungen](https://www.dibt.de/de/wir-bieten/technische-baubestimmungen) und den [österreichischen Umsetzungsstand](https://www.oib.or.at/kernaufgaben/oib-richtlinien/) projektbezogen prüfen. Für die grafische Darstellung siehe [DIN EN ISO 3766](https://www.dinmedia.de/de/norm/din-en-iso-3766/66056354) sowie für Österreich [ÖNORM EN ISO 3766](https://www.bdb.at/Service/NormenDetail?id=186299) und [ÖNORM A 6220](https://www.bdb.at/Service/NormenDetail?id=407248).

Unter **Vorgaben je Achsabschnitt** die Quelle, Anfang und Ende in mm sowie die vorgegebene Querkraftbewehrung in cm²/m erfassen. Zusätzliche Grenzen für Achs- und Schenkelabstand sowie das gerade Hakenende sind möglich. Die Auswertung nennt das maßgebende Bügelpaar. Die Teilbereiche müssen nicht mit den grafischen Zonen übereinstimmen.

Die Grundwerte gelten für alle Träger des Projekts. Die ergänzenden Prüfprofile bleiben an Bauteil und Quellstand gebunden. **Ausgabe → Prüfprotokoll · alle Vorschauen** speichert auch bei Abweichungen einen eigenen HTML-Bericht. Astra nutzt dasselbe Prüfergebnis. Geprüft werden die sechs Deckungsangaben, Abstände aufeinanderfolgender Bügel einschließlich Bereichsübergängen, lichte Weiten paralleler Stäbe, Biegerollendurchmesser und Verankerungsvorgaben je Bügelende. Widersprüche sperren Übernahme und Ausgabe. Leere Prüfwerte bleiben offen. Die optionale [EC2-Querschnittsbemessung](docs/EC2.md) ergänzt diese Detailprüfung. Nationale Normtexte sind nicht enthalten.

Bei geneigten Trägern beide Z-Höhen angeben. Stationen liegen entlang der räumlichen Achse. Zusätzliche Querschnitte mit Achsmaß, Breite und Höhe erfassen. Unter **+ Bereich kopieren** einen eigenen Bereich benennen, seine Grenzen anpassen und bei Bedarf als Auflagerzone kennzeichnen. Jeder Bereich hat eigene Abstände, Fixierungen und Formparameter. An gemeinsamen Endachsen zählt bei gleicher Form ein Bügel. Für einen markierten Bügel lässt sich im Schnitt ein Fixpunkt vormerken. Unter **Vorgabe** dessen Achsmaß anpassen und fixieren. Die Vorschau vor der Übernahme kontrollieren.

Das HTML-Planblatt ist für A3 quer angelegt. Es enthält eine abgewickelte Längsansicht, Schnitte je Biegeform und Bereich, eine Verlegeanweisung mit den tatsächlichen Teilungen, Positionsverweise, Formskizzen und das Schriftfeld. Die Stahlliste summiert Bügel je Position. Für die Massen zusätzlich je Durchmesser die Längenmasse in kg/m eintragen, beispielsweise im Format `10=0,617` für einen synthetischen Test. Fehlende Werte bleiben offen. Für maßstäbliche Ansichten den Nenner im Planblatt eintragen, etwa 10 für 1:10. Ohne Nenner bleibt die Zeichnung schematisch. Der Export von Zeichnung, Liste und PLAN-Entwurf verlangt vollständig definierte Endhaken und Eckradien für jede Form. Für feste Auflager unter Vorgabe die Auflagerform ergänzen. Listenbilder sind verkleinert.

Die abgewickelte Längsansicht verteilt sich automatisch auf nummerierte A3-Blätter. Die gemeinsame Anschlussstation benachbarter Blätter zählt in der Liste nur einmal. Die Schnitte zeigen die tatsächlichen Bogenachsen. Bei zu großen Querschnitten weist die Anwendung den erforderlichen Mindestnenner aus.

**Drucken** · A3 quer, 100 %, keine Anpassung und keine Browser-Kopf- oder Fußzeilen. Auf jedem Zeichnungsblatt die Kontrollstrecke zwischen den Strichmitten mit 100 mm vergleichen. Bei Abweichung die Druckeinstellungen korrigieren. Die Ausgabe bleibt ein Prüfentwurf.

## Platten und Wände

Für den gemeinsamen Gebäudelauf gibt es die [Wand-Platten-Anschlüsse und den Vergleich der Bewehrungslagen](docs/Plattenanschluss.md) sowie [Querkraft und Bügel an Platten](docs/Plattenschub.md).

Im [Gesamtmodell](docs/Gebaeude.md) lassen sich Wände und Platten aus einem STRUCT-Bericht gruppieren, gemeinsam bemessen und mit allen Stablisten ausgeben. Zusätzlich stehen die [Pfahlkopfplatten](docs/Pfahlkopf.md) mit einem eigenen räumlichen Stabwerk und Pfahlplan bereit.

Unter **Platten und Wände** lassen sich Schalen aus einem STRUCT-Bericht zum geöffneten PLAN-Projekt übernehmen oder eigene Flächen mit Öffnungen anlegen. REBAR berechnet die Bewehrung in vier Lagen, vergleicht engere Teilungen und gibt die tatsächlichen Staborte samt Zuschnitt aus. Die [Anleitung](docs/Flaechen.md) erklärt die Schnittgrößen, die Eingabe, die unabhängige Durchstanzprüfung und den Export.

## Astra mit lokalem Modell

Standardmäßig prüft REBAR geometrisch mit lokalen Regeln. Für freie Anweisungen auf diesem Rechner einen rein lokal betriebenen, OpenAI-kompatiblen Inferenzserver mit JSON-Unterstützung bereitstellen. Unter **KI auf diesem Rechner** Port und Modellname eintragen und den Offlinebetrieb bestätigen. KIONOV_AI_PORT und KIONOV_AI_MODEL können die Felder vorbelegen. Für Grat werden Port 18473 und Modell grat vom gemeinsamen Starter gesetzt. Der lokale Client deaktiviert Thinking und beschränkt Grat auf eine kurze Werkzeugantwort. Mit `--check-astra` lässt sich ein synthetischer Auftrag ohne Projektdatei prüfen. Die Anwendung benötigt dafür curl im Suchpfad. Sie spricht ausschließlich 127.0.0.1 an, ohne Proxy oder Weiterleitungen. Keine Cloud-Modelle oder weiterleitenden Server verwenden.

Unter **KI auf diesem Rechner** kannst du Astra in eigenen Worten fragen, etwa „Könntest du die Bügel in der Mitte alle zwölf Zentimeter setzen?“ oder „Wie viele liegen dort?“. **Astra fragen** sendet die Nachricht, die letzten drei Gesprächsschritte, die Auswahl und die Verteilungsdaten des aktuellen Trägers an den bestätigten lokalen Server. Er muss strukturierte Antworten mit JSON-Schema unterstützen. Ein Projekt- oder Trägerwechsel beendet den Gesprächskontext. Bei Rückfragen einfach im selben Feld antworten. Ohne Server bleibt das Formular nutzbar.

Das Modell erkennt die Absicht. Lokale Regeln vergleichen Maße und Ziel, prüfen die Geometrie und die eingegebenen Projektgrenzen. Unterstützt sind Auskünfte, Abstand und Höchstabstand, relative Abstandsänderungen, Feldgrenzen, Fixierungen, Durchmesser, Radius, Querversatz und Rücknahme. Änderungen betreffen jeweils eine Eigenschaft eines vorhandenen Bereichs. Eine Rücknahme bezieht sich auf die Verteilung des gesamten Trägers. Für die Maßprüfung unterstützt Astra Zahlen mit mm, cm oder m und gängige deutsche Zahlwörter, soweit sich ganze Millimeter ergeben. **In Vorschau anzeigen** überträgt den Vorschlag ins Formular. Die Übernahme bleibt eine eigene Handlung.

## Ausprobieren

Wähle **Öffnen → Campus Lindenhof · Beispiel** für [UZ-04 im Testprojekt P27](beispiele/Feld.json). Der 6 m lange Träger und sein Querschnitt von 300 × 550 mm stammen aus dem synthetischen PLAN-Modell. Deckung, Längsstäbe, Auflagerbügel, Freigaben und Bemessung sind ergänzte Testdaten.

1. Vergleiche **Entwurf** und **Vorschau** zwischen 1.200 und 4.800 mm. Aus 21 Bügeln werden bei exakt 15 cm 25 Bügel mit 24 Abständen. Die vier Auflagerbügel bleiben stehen.
2. Setze das Ende auf 4.850 mm. Astra meldet 50 mm Rest. Nur **Höchstens** erlaubt eine gleichmäßige Aufteilung mit ganzen Millimetern. Probiere auch 6.001 mm und eine Eingabe ohne Einheit. Korrigiere beides mit **STRUCT-Vorgabe**.
3. Unter **Vorgabe** eine Innenachse bei 2.400 mm fixieren oder die Bügel 26 mm seitlich verschieben. Der Schnitt zeigt den Konflikt mit L-01 und L-03. Korrigiere die Verschiebung auf 0 mm.
4. Übernimm die Vorschau bei Astra lokal. Unter **Auszug** öffnet B-12 alle Feldbügel im Modell, eine einzelne Achse öffnet den Schnitt. Strg+Z stellt die vorige Verteilung wieder her. Nach erneutem Laden lässt sich der vorige Stand als Vorschau aufrufen.
5. **PLAN-Prüfentwurf speichern** schreibt eine lokale JSON-Datei in den gewählten Ordner. Strg+S sichert separat den bearbeitbaren Fachentwurf.

**Entwicklungsgrenze**

Die geometrische Verteilung folgt der Eingabe. Im EC2-Bereich kann REBAR den Querschnitt und den Stahlbedarf für ausgewählte Einwirkungen vergleichen. Maßgebende Abstandsgrenzen sind vorzugeben. Eine Freigabe erteilt die Anwendung nicht.

Astra verwendet hier lokale Regeln. Vorschläge lassen sich prüfen, übernehmen und zurücknehmen. Optional lässt sich ein lokaler Modellserver für kontextbezogene Werkzeugvorschläge aktivieren. Der [Produktentwurf](docs/Produkt.md) beschreibt den geplanten Ausbau.

## Mit einem PLAN-Projekt arbeiten

Ziehe eine .kplan-Datei im Format 2 ins Fenster oder öffne sie über **Strg+O**. Beim Projektwechsel wird der gespeicherte Modellstand geprüft. In der Objektliste kannst du nach Art oder Kennung filtern, im Grundriss das Geschoss wechseln, zoomen und Bauteile auswählen. Unter **Projektstand** findest du „Bauteilbezug für die Detailplanung“. Ein Klick auf den Geschossnamen öffnet die entsprechende Ebene.

Bei PLAN-Linien zeigt REBAR das Geschoss und die Oberkante Fertigfußboden (OK FFB). Ab dem Bezugsgeschoss zählt jeder Schritt die lichte Höhe unten und die Rohplatte samt Aufbau oben. Die Berechnung erfolgt in Metern, die Achse wird in ganzen Millimetern geführt. Der Grundriss zeigt Plattenrand, Dachrand im letzten Geschoss und Treppenöffnungen der jeweils oberen Platte als Kontext. Daraus wird keine statische Lage oder Kollisionsfreiheit abgeleitet.

Wähle für eine lokale Achse einen manuellen Versatz ab OK FFB oder absolute Z-Werte. Bei fehlender Kote bleibt nur die absolute Eingabe. Ein Wert gilt für beide Endpunkte, zwei Werte erlauben Neigung. Frühere absolute Eingaben bleiben absolut. STRUCT-Z wird nur bei passendem freigegebenem Bemessungsergebnis als bestätigt bezeichnet. Die Originaltokens von Geschoss, Platte, Belag und Dach bleiben bei vorhandener Registrierung erhalten. Fehlende Höhen oder historische Kennungen bleiben offen. Geänderte Quellrevisionen erfordern eine erneute Zuordnung.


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
cargo run --locked -- --check --beispiel
cargo run --locked -- --check "Projekt.kplan"
cargo run --locked -- --capture Sichtprobe.png --size 1440x900
cargo run --locked -- --grat
```

`--check` gibt lokal eine JSON-Zusammenfassung aus. Bei echten Projekten kann sie Projektangaben enthalten. Für Screenshots einen freien Dateinamen wählen. `--grat` zeigt den App-Rahmen ohne zweite Wortmarke. Eine Integration in die Systemleiste wird dadurch nicht simuliert.

**Fachauftrag öffnen**

Über **Öffnen → Auftrag oder Fachentwurf** den PLAN-Auftrag laden. Für echte Projekte wird das passende lokale [Fachpaket](docs/Anbindung.md) benötigt. Ohne bestätigte Zuordnung bleibt die Modellansicht verfügbar.

Die [Entwicklungsanleitung](docs/Entwicklung.md) beschreibt die Codebereiche, den optionalen Windows-Build und die Testdaten. [Design.html](docs/Design.html) nach dem Klonen direkt im Browser öffnen. Die Galerie enthält den laufenden Arbeitsplatz und 2 Entwurfsansichten. Die Anzeige auf GitHub funktioniert über [Design.md](docs/Design.md).

## Längsbewehrung bearbeiten

Öffne einen Träger und wähle **Längsbewehrung · Bemessung, Verankerung und Stöße**. Unter **Längsbewehrung zuordnen** stehen die Stäbe aus der Trägervorgabe bereit. Ohne Zuordnung bleiben die Linien schematisch und der Auszug umfasst nur Bügel.

1. Hinterlege den Bemessungsstand, die verantwortliche Person, die Stahlsorte und die bestätigte Schließform. Ergänze die Hakenmaße der Bügel einschließlich Auflager in der Vorgabe.
2. Trage je Stab Anfang und Ende entlang der räumlichen Achse in mm ein. Gib an freien Enden die tatsächlich reservierte gerade Verankerung und das geforderte Maß an. An Stoßenden bleiben beide Felder leer.
3. Verbinde die Stäbe in Achsrichtung mit **+ Übergreifungsstoß**. Gib Mindestlänge, maximalen lichten Abstand und die Station für den Wechsel der Anrechnung vor.
4. Wähle je **Nachweisabschnitt** die Stäbe aus und erfasse Lage, Stationen und As in cm² aus der Bemessung. Prüfe die Teilergebnisse und bestätige die Übereinstimmung. Änderungen am Quellstand oder den Detailangaben verlangen eine erneute Bestätigung. Unvollständige Eingaben lassen sich lokal speichern und korrigieren.
5. Die Ausgabe trennt Bügel und Längsstäbe. Im CSV bezeichnet Art die Zeilen für Bügel, Stab, Stoß und As. Die Längenmasse wird je Durchmesser eingegeben. Die Bestätigung dokumentiert die Zuordnung im Entwurf und ist keine Freigabe.

[Übungsdatei mit Stoß](beispiele/Laengsbewehrung.json) enthält ausschließlich synthetische Eingaben. Die Bestätigung ist bewusst offen. Nach dem Prüfen und Bestätigen liegen L3 und L5 von 2200 bis 2800 mm nebeneinander. Ab 2500 mm zählt L5 anstelle von L3. Mit L4 ergeben sich unten durchgehend 3,079 cm² im nachgewiesenen Bereich von 300 bis 4700 mm.

### Verbund und Endformen

Für Längsstahl unter **Längsbewehrung** das Land passend zum Planblatt und die projektbezogene Quelle einschließlich Ausgabestand eintragen. Der Ansatz für Stahlspannung und Verbundfestigkeit lässt sich am Einzelstab überschreiben. Faktoren und Minima gelten für den Träger. Bei Stößen die Suchweite je Seite, den zulässigen Flächenanteil und den Gesamtfaktor einschließlich des angesetzten Stoßanteils angeben. Unbestätigte oder unvollständige Altstände bleiben bearbeitbar. Die Ausgabe mit Längsstahl erfordert eine neue Bestätigung.

Für eine 90°-Verankerung den Anfang oder das Ende der geraden Hauptachse als Tangentenstation eingeben. Die vorhandene Strecke bezeichnet nur den geraden Abschnitt auf der Hauptachse. Den Achsradius, die Richtung im Schnitt und die gerade Länge nach dem Bogen gesondert eintragen. Der Mindestdorn ist eine Fachvorgabe. Beim Bügel lässt sich der Schluss oben, unten, links oder rechts anordnen. Die Enden heißen beim seitlichen Schluss oben und unten. Die genauen Bezeichnungen und Rechengrenzen stehen in der [Normprüfung](docs/Normpruefung.md).

### STRUCT-Bericht zur PLAN-Linie

Eine echte PLAN-Datei öffnen, die Linie wählen und den Träger anlegen oder bearbeiten. Unter **STRUCT · globalen Rechenlauf zuordnen** den lokalen JSON-Pfad und die Modellkennung aus PLAN eintragen. Den Bericht prüfen und erst nach Abgleich der Grundachse, Versätze und Maße zuordnen. Übernommen werden die absoluten Z-Werte einschließlich Z-Versatz und b/h. Die Grundrissachse bleibt bei PLAN. Die verlegte Achse berücksichtigt den Versatz in allen drei Raumrichtungen. Lokale Endkräfte stehen je Lastfall und Element zur Verfügung. Beim Lösen der Zuordnung bleiben die Maße zur manuellen Bearbeitung erhalten.

Akzeptiert werden Berichte mit Modell und Snapshot oder ein entsprechender PLAN-Entwurf mit result.payload. Eine Modellkennung fehlt bei nicht verknüpften STRUCT-Berichten. Dann ist eine eindeutige Zuordnung nicht möglich. Der Import erwartet eine gerade, gleichgerichtete Achse, konstanten Querschnitt und ganze Millimeter. Er prüft die Konsistenz des Rechenlaufkennzeichens und speichert den Dateiprüfwert. Er löst das FEM-System nicht erneut. Ein neuer Bericht ist ausdrücklich einzulesen. Eine geänderte PLAN-Revision erfordert eine neue Zuordnung.


### Räumlicher Abgleich mit PLAN

Im Arbeitsbereich **PLAN · Sonderwände und Schichtdecken prüfen** für jeden Träger den Achspunkt relativ zur linken oberen Querschnittsecke eintragen. Im Blick vom Anfang zum Ende zeigt X nach rechts und Y nach unten, beide senkrecht zur räumlichen Stabachse. Der Bezug bleibt bei wechselndem Profil konstant. Der Freiraum ist eine Projektvorgabe in mm. Bei 0 wird bereits die Berührung geprüft. Es gibt keinen voreingestellten Normabstand.

1. Im Dialog für den jeweiligen Träger die für den Einbau vorgesehenen Wände oder einzelnen Schichten auswählen und die Zuordnung begründen. Alle anderen Körper gelten als Fremdkörper. Öffnungen bleiben unabhängig von der Wahl gesperrt. Der Einbau kennzeichnet beabsichtigte Überschneidungen. Die vollständige Einbettung oder erforderliche Deckung im Fremdmodell ist damit nicht nachgewiesen.
2. Tatsächliche Längsstabenden, Bügel und Haken ergänzen. Unter **Stab, Bereich und Abstand** oder im **Auszug** eine Zeile wählen. Der Schnitt springt zur nächstgelegenen Millimeterstation. Der Ring markiert den Prüfpunkt, die Linien die zugehörige Teilzelle. Im Modell ist auch der Bereich längs der Achse markiert. **Markierung lösen** führt zur normalen Auswahl zurück.
3. Geometrie oder Einbauzuordnung korrigieren, Änderungen speichern und erneut öffnen. Die Anwendung berechnet beim Wechsel der Eingabe, Vorschau oder Revision den Befund neu. Sie schreibt niemals in PLAN. Vor Listen oder Rückgabe werden Revision, Prüfwert und Quelldaten erneut abgeglichen.
4. Eine Kollision oder ein ungeklärter Bezug sperrt Planblatt, CSV und PLAN-Rückgabe. Das Prüfprotokoll der Vorschau bleibt verfügbar. Die Abstandsübersicht nennt alle betroffenen Paare und Einbaubereiche sowie je Stabteil die nächste freie Öffnung und den nächsten freien Fremdkörper. Bei Überschneidung beträgt der lichte Abstand 0. Das Stationsintervall umfasst den ersten bis letzten betroffenen Punkt desselben Paars, auch bei getrennten Teilbereichen. Bei freien Paaren wird die nächste Station angegeben. Die zusätzlichen CSV-Zeilen **PLAN-Abstand** sind keine weiteren Stahlpositionen.

BIM-12 berücksichtigt Unterkante ab OK FFB, Gefälle je Schicht, Ränder und Öffnungen mit Schichtwahl. Für BIM-10 werden Bogen, Neigung, veränderlicher Querschnitt, Brüstung und Laibung ausgewertet. Für die Abstandsprüfung gelten Körperhülle und Öffnungen als getrennte Prüfvolumen. Eine Öffnung im Fremdkörper ist kein zulässiger Durchgang. Gewöhnliche Geschossplatten und weitere Objektarten werden nicht als zusätzliche BIM-12-Körper gezählt. Nicht verwertbare Angaben wie eine fehlende Geschosskote oder ein dachgebundener Wandkopf sperren den Abgleich. Der Textbeleg kann diese Sperre nicht aufheben.

### Entwurf öffnen und Schnittgrößen abgleichen

`kionov-rebar.exe Traeger.kplan --entwurf Bewehrung.json` öffnet den editierbaren Entwurf. Die normale Ladeprüfung vergleicht den PLAN-Bezug einschließlich Revision und Prüfwert. Mit `--check` wird nur geprüft. Mit `--planblatt NeuerPlan.html` wird der gespeicherte Stand ausgegeben. Ein neuer STRUCT-Lauf wird separat zugeordnet.

Unter **STRUCT · Schnittgrößen nach Zone und Station** Gesamtträger, Verlegebereich oder As-Abschnitt auswählen. Die Station läuft ab A. Bei einem Sprung steht links der Grenzwert aus kleineren Stationen und rechts der aus größeren. Am Bereichsanfang gilt die rechte Seite, am Bereichsende die linke. Für jede Komponente stehen positive und negative Extremwerte der tatsächlich gelieferten Stationen mit dem vollständigen zugehörigen Kraftvektor zur Verfügung. Ein Klick zeigt die zugehörige Station. Die Auswahl wird im Entwurf gespeichert. Der HTML-Bericht zeigt die Analysewerte und den Vergleich, die CSV bleibt eine Stahlliste.

REBAR prüft bei `kionov.member-sections/1` die lokale Basis, soweit mitgeliefert, das Elementnetz und die Lastfälle. Auf dem linken Stabteil gelten die negierten lokalen A-Kräfte und die B-Kräfte. Für konstante Linienlasten je Element werden N, Vy und Vz linear aus den Endwerten verglichen. Mt bleibt konstant. Über x in Metern ab Elementanfang ergibt das Integral von Vz die Änderung von My und das negative Integral von Vy die Änderung von Mz. Die Vergleichstoleranz beträgt 10⁻⁶ plus 10⁻⁹ mal Betrag des Vergleichswerts in kN bzw. kNm. Diese Kontrolle ergänzt keine Stationen. Weder der Lastansatz noch die Vollständigkeit der Zwischenextrema werden damit nachgewiesen. Im Bericht gelten höchstens drei Nachkommastellen und ein Anzeigeschwellwert von 10⁻⁹ für numerisches Rauschen. Die JSON-Werte bleiben unverändert.

Der gesonderte Integrationstest erwartet den synthetischen Teststand STRUCT-REBAR-TEST in `REBAR_ABGLEICH`. Mit `cargo test --locked gemeinsamer_nachweis -- --ignored --nocapture` liest er Traeger.kplan und Bericht.json, legt Bewehrung.json nur bei fehlender Datei an und prüft das Wiederöffnen einschließlich HTML- und CSV-Ausgabe.

## Lizenz

Für den [Quellcode von KIONOV.rebar](https://github.com/KION-OV/rebar) gilt die [GNU Affero General Public License](LICENSE) ausschließlich in Version 3 (`AGPL-3.0-only`). Die [gemeinsame 3D-Engine](https://github.com/KION-OV/ansicht3d) verwendet [dieselbe Lizenz](module/ansicht3d/LICENSE).

Für die mitgelieferten Schriften [Inter](assets/Inter-Lizenz.txt) und [Montserrat](assets/Montserrat-Lizenz.txt) sowie die [Lucide-Symbole](assets/Lucide-Lizenz.txt) gelten die jeweils verlinkten Lizenzen. Weitere Abhängigkeiten behalten ihre eigenen Lizenzen.
