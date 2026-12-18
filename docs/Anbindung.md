# KIONOV.plan und Astra in KIONOV.rebar

## Im aktuellen Programm

Der Leser akzeptiert die PLAN-Einheit m und die explizite Angabe mm im Feld `lengthUnit`. Ohne Angabe gilt das bisherige Meterformat. Zeichnungsobjekte, Geschosshöhen, Schichtdicken, Öffnungen und Randversätze werden vor der Zuordnung auf Meter gebracht. Neigungen, Richtungen, IDs und Achsenfolgen bleiben unverändert. Unbekannte Einheiten halten den Import an.

Für den [Stützenkorb](Stuetzenkorb.md) wird eine vorhandene Stützenreferenz oder ein in STRUCT ausdrücklich bestätigter Punkt einer Linie oder eines Kreises benötigt. Der Punkt legt ausschließlich X und Y fest. Die Stützenhöhe und die Abmessungen stammen in diesem Fall aus dem bestätigten STRUCT-Modell. Die automatische Übernahme prüft Revisionsbezug und Achslage erneut.

Der lokale Leser öffnet einen gespeicherten Stand im SQLite-Format 2. Die Verbindung ist schreibgeschützt. Header, Schema, Revision und SHA-256-Prüfwerte der Daten werden geprüft. Die Objektverweise müssen mit den Ebenen und den zugehörigen Wänden übereinstimmen. Ein fremdes Format, eine unvollständige Zuordnung oder beschädigte Prüfdaten führen zu einer Fehlermeldung. Der bisher geöffnete Stand bleibt verfügbar.

Je Ebene zeigt die Fachansicht „Bauteilbezug für die Detailplanung“. Grundlage sind die übernommenen Zeichenobjekte. Die Achslängen sind keine Stahllängen. Die Anzeige macht keine Annahmen zu unbekannten fachlichen Eigenschaften.

Der Arbeitsentwurf im Format `kionov.fach/1` enthält Modul, Projekt, Revision, Prüfwert und Bearbeitungszustand. Ein anderer Quellstand wird beim Laden abgewiesen. Speichern verwendet einen neuen Namen und prüft das Ergebnis durch Wiederlesen. Die Quelle bleibt unverändert. Zwischenstände sind lokal. Eine Serververbindung ist nicht erforderlich.

## Übergabe und Testdaten

Die folgenden beiden JSON-Dateien enthalten ein synthetisches Modell und die erwartete Übergabe für dieses Modul. Sie sind Entwicklungsbeispiele und keine direkt in PLAN zu öffnenden Projektdateien.

- [Synthetischer Quellstand P27](../beispiele/PLAN-P27.json)
- [Auftrag und erwartetes Ergebnis](../beispiele/uebergabe.json)
- Modulkennung rebar im Vertrag kionov.plan-handoff/1
- Fachaktion layoutLinks mit Fokus auf UZ-04, D-17

### Daten aus PLAN

Betonbauteile, Querschnitte, lokale Achsen, Aussparungen, Anschlussgeometrie, Geschosse und Referenz auf den freigegebenen Tragwerksstand.

### Fachdaten ergänzen

REBAR ergänzt die fachlich vorgegebenen Bewehrungsanforderungen, Formen, Stabpositionen und Listen. Geometrie stammt auch bei einer Übergabe aus STRUCT aus der zugehörigen PLAN-Revision.

### Bei neuer Revision

Eine geänderte Öffnung verlangt die erneute Prüfung aller berührten Stäbe und Auszüge. Bei abweichendem Tragwerksstand keine automatische Neuverlegung.

### Rückgabe an PLAN

Bewehrungsansicht, markierte Kollisionen und Positionsverweise je Betonbauteil.

## Astra anbinden

1. Für den gewählten Bereich nur zulässige Daten aus dem bestätigten Quellstand lesen. Den Umfang und fehlende Werte sichtbar machen.
2. Einen typisierten Auftrag mit Projekt, Revision, Prüfwert und eindeutiger Vorgangskennung erstellen. Den Auftrag fachlich validieren, bevor ein Werkzeug läuft.
3. Das Werkzeug erzeugt einen Entwurf mit Quellen und Annahmen. Änderungen am Quellstand während des Laufs führen zu einem sichtbaren Konflikt.
4. Betroffene Objekte markieren, die vorgeschlagene Änderung erklären und Korrekturen zulassen. Übernehmen und Rücknahme protokollieren.
5. Nur eine berechtigte Person entscheidet über die Weitergabe. Das Ergebnis muss erneut gegen den Ausgangsstand geprüft werden. Einen identischen Auftrag höchstens einmal anwenden.

Der aktuelle Astra-Bereich verwendet lokale Regeln aus [fach.rs](../src/fach.rs). Modellzugriff, KI-Dienst, Werkzeugberechtigungen und sicherer Rückkanal sind getrennte Entwicklungsaufgaben.

## Lokaler Ablauf für REBAR-01 bis REBAR-04

[Vertrag](Koordination.md) und [Schema](plan-handoff-v1.schema.json) regeln Auftrag und Rückgabe. Der Zwischenstand verwendet zusätzlich ein **modulinternes Begleitformat** wie [Feld.json](../beispiele/Feld.json). Für eine echte Datei Haus.kplan wird Haus.rebar.json im selben Ordner erwartet. Die produktive Bereitstellung durch PLAN und STRUCT steht aus. Die eingetragenen Rechte und Freigaben müssen aus einer vertrauenswürdigen Übergabe stammen. REBAR hat keinen Zugriff auf eine zentrale Rechte- oder Signaturprüfung.

- Die JSON-Datei enthält fixtureOnly, request, plan und structure. Das Beispiel lässt sich über den ursprünglichen P27-Auftrag oder das Paket öffnen. Bei echten Daten gilt fixtureOnly=false. Der unveränderte request kann separat geöffnet werden. Fokuskennungen müssen im Modell auflösbar sein. D-17 bleibt im Beispiel reiner Kontext. Eine Öffnungsprüfung ist nicht enthalten.
- plan liefert canDraft, release, modelId, snapshotHash, memberId, objectVersion und für echte Quellen zusätzlich revisionDigest aus der internen Format-2-Revision. Die Revision im Auftrag entspricht der ursprünglichen Revision im Buch. Die Anwendung vergleicht die Endpunkte der im Grundriss projizierten Achse mit der zugeordneten PLAN-Linie. Die 3D-Achse, Querschnitt und Deckungen müssen explizit vorliegen. Eine Linie für sich genügt nicht.
- axisMm enthält Anfang und Ende in lokalen XYZ-Koordinaten. sectionMm enthält Breite und Höhe. coverMm bezeichnet die Deckung zur Bügelaußenseite links, rechts, oben, unten, am Anfang und Ende. structure.axisM und sectionM werden zum Vergleich genau einmal von Metern in Millimeter umgerechnet. Nur resultType=designResult mit status=released und Freigabereferenz erlaubt die paketbezogene Rückgabe. Andere Ergebnisarten und fehlende Freigaben erlauben die lokale Detailbearbeitung.
- initial ist die Ausgangslage einschließlich der Form der gesperrten Auflagerbügel. proposal ist die Vorgabe. Beide verwenden ganzzahlige Millimeter, außer spacing mit explizitem mm oder cm. maximum unterscheidet Höchstabstand und exakten Schritt. locks sind feste Innenachsen. Die Teilung beginnt je Fixpunkt neu. Bei Höchstabstand unterscheiden sich die ganzzahligen Schritte höchstens um einen Millimeter je Teilbereich.
- Geschlossene Rechteckbügel werden durch ihre Achskurve mit Biegeachsenradius beschrieben. longitudinalMm enthält Kennung, Querlage ab links, Tiefe ab oben und Durchmesser für durchgehende Längsstäbe. Die geometrische Prüfung vergleicht den Abstand zur Bügelachse mit der Summe der Radien. Ohne geometrische Endangaben sind Haken nur beschreibend. Bei offenem Radius sind die Ecken schematisch. Die optionale zugabe in mm ist die vorgegebene Nettolängendifferenz beider Haken zur geschlossenen Achskurve. Für Altstände mit Radius, Hakenbezeichnung und Zugabe enthält die Liste die rechnerische Achslänge aus vier Geraden und vier Viertelkreisen plus Zugabe. Es gibt keine Fertigungsfreigabe, Normprüfung oder Bemessung.
- Beim Laden, Übernehmen, Speichern und vor der Rückgabe werden echte Quellen erneut gelesen. Ein geänderter Stand verlangt eine neue Zuordnung. Der lokale Fachentwurf enthält Eingabe, Entwurf und letzten übernommenen Vorgänger. Frühere reine Teilungsversuche haben keinen ausreichenden Quellenbezug und werden mit Hinweis abgewiesen.
- Der Auszug gruppiert Feld und Auflager getrennt nach Bereich und Form. Die Achse bestimmt zusammen mit Modell, Bauteil, Marke und Bereich die Kennung. Jede Position referenziert Objektversion, PLAN- und STRUCT-Stand und Auftrag. Die Rückgabe enthält die Ausgangslage zur Rücknahme. Im gewählten Ordner ist der Dateiname aus der Vorgangskennung abgeleitet. Identische Daten bleiben unverändert, andere Inhalte mit gleicher Kennung werden abgewiesen. Die ordnerübergreifende Eindeutigkeit und Rücknahme nach Import sind Aufgaben des Empfängers. Ein lokaler Widerruf ändert keine bereits gespeicherte Datei.

## Persönlicher PLAN-Auftrag

Öffne eine .kplan-Datei und wähle die Linie für den Träger. Ergänze seine Fachangaben oder öffne das passende Fachpaket. Wähle **PLAN-Auftrag verknüpfen** für den aktuellen Träger. Der [gemeinsame Adapter](../src/planauftrag.rs) liest das persönliche Register schreibgeschützt. Die Bindung enthält die vollständige Revisionsbezeichnung einschließlich Standnummer, den Snapshot des Auftrags, Modell, Fokus und Vorgangskennung. Sie wird im Entwurf gespeichert. Jeder Fokus muss im aktuellen Modell auflösbar sein.

**Entwurf für PLAN speichern** schreibt den ausgewählten Träger als überprüfbaren Vorschlag für den Eingang in PLAN. Die Anwendung liest vor der Rückgabe die .kplan-Datei und den Auftrag erneut. Änderungen, fehlende Berechtigung und Widerruf sperren die Registerrückgabe. Das Register gewährt keine Bemessungsfreigabe. Lokal ergänzte Angaben behalten ihre Herkunft. Unabhängig vom Register bleiben lokale Arbeit und Listenausgabe möglich. Kein automatischer Import oder Versand.

## Projekt und Fachpaket

Ein eigenes Projekt im Format kionov.rebar/1 enthält lokale Geometrie, Träger, Vorgaben, Auswahl und offene Eingaben. Ein PLAN-Entwurf bleibt kionov.fach/1. Beide halten bis zu 256 Träger mit je einem Hauptfeld und bis zu 64 weiteren Feldern oder Auflagerzonen. Ein Begleitpaket darf auch ein Array mit einem vollständigen Auftrag je Träger und verschiedenen Vorgangskennungen sein. Das Feld plan.exclusionsMm ist optional und enthält je Sperrbereich Kennung, Anfang und Ende. Die Prüfung umfasst die gesamte Bügelbreite in Achsrichtung. Aus freien 3D-Öffnungen werden keine Sperrbereiche abgeleitet.

Lokale Projekte und Ergänzungen tragen die Herkunft KIONOV.rebar und keine externe Freigabe. Die X- und Y-Koordinaten einer gewählten PLAN-Linie sind gesperrt. Die Liste zeigt getrennt die Form des Feldes und die ursprüngliche Auflagerform. Die Achse im Modellbezug wird pro Position aus dem lokalen Abstand und dem normierten Richtungsvektor bestimmt.

## Mehrfeldträger

Die beiden Höhen in axisMm dürfen abweichen. Stationen folgen dem räumlichen Richtungsvektor entlang einer geraden Achse. PLAN liefert optional sectionsMm als aufsteigende Tripel aus Station, Breite und Höhe. STRUCT muss dieselben Stationen in sectionsM in Metern bestätigen. Rechteckmaße werden ab der linken oberen Bezugskante linear interpoliert und auf ganze Millimeter gerundet. Nach der letzten Station gelten deren Maße. Die Längsstäbe behalten ihre lokalen Koordinaten.

initial und proposal dürfen zones mit name, support und distribution enthalten. distribution verwendet dieselben Felder wie das Hauptfeld ohne weitere Unterbereiche. anchorage enthält zwei explizite Verankerungsmaße. Ohne geometrische Endhaken dient zugabe als pauschale Nettodifferenz für die rechnerische Länge. Verschiedene Formen erhalten je Träger getrennte Teilmarken. Die Positionskennung bleibt an Bauteil, Ausgangsmarke, Bereichsart und Achsmaß gebunden. Die Ausgabe enthält den räumlichen Bezugspunkt anchorMm, die Form und den Regelwerksbezug des Planblatts.

## Stabachse und Druck

Das optionale Objekt haken in jeder Verteilung enthält unten (true für die Unterseite), abstand als Abstand der Tangentenpunkte auf der mittig unterbrochenen Seite sowie links und rechts als Tripel aus Biegewinkel in Grad, Achsradius und geradem Endstück in mm. Beide Enden biegen in der Schnittebene nach innen. Der unterstützte Geometriebereich ist 90 bis 180 Grad. Die Längen stammen aus den Tangenten und den Produkten aus Radius und Winkel im Bogenmaß. Eine vorhandene pauschale Zugabe wird dabei ignoriert. Verankerungen bleiben separate Vorgaben. Die Prüfung umfasst Längsstäbe und geometrische Grenzen der unterstützten Form. Andere Verschlüsse, räumliche Hakenversätze und Maschinenkorrekturen sind nicht abgedeckt.

Unter schedule enthält axisCurveMm die lokalen Linien und Kreisbögen mit Winkeln im Bogenmaß im Schnitt, X nach rechts und Y nach unten. Formkennung und Stabkennung verbinden diese Daten mit der Verteilung. Das Planblatt verwendet massstab als Textfeld für den Nenner. Die abgewickelte Länge entspricht der räumlichen Trägerachse. Der Druck stellt 1 SVG-Einheit als 1 mm auf dem A3-Zeichnungsblatt dar.
