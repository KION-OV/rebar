# KIONOV.rebar · Bewehrungsplanung

[Start](../README.md) · [PLAN und Astra](Anbindung.md) · [Ansichten](Design.md) · [Übergabe](../beispiele/uebergabe.json) · [Arbeitspakete](Arbeitspakete.md)

Interner Entwicklungsentwurf · 17.12.2026 · Die Bilder zeigen beabsichtigte Arbeitsschritte mit Beispieldaten.

> Dieses Dokument beschreibt das Produktziel. Den heute ausführbaren Umfang und die Grenzen der Entwicklungsversion zeigt die [Startanleitung](../README.md).

## Ziel und Nutzer

Eine vorgegebene Bügelverteilung an UZ-04 so bearbeiten, dass Schnitt, räumliche Ansicht und Auszug derselben Positionsliste übereinstimmen.

Die Tragwerksplanung gibt die Bewehrung vor. Konstruktion und Zeichnung setzen sie um. Die prüfende Fachperson kontrolliert Verlegeplan und Biegeliste vor der Ausgabe.

## Entwurfsansicht

![Räumliche Bügelverlegung an UZ-04 mit ausgewähltem Bügel B-12, Querschnitt und 25 Positionen im Feld.](Bilder/KIONOV.rebar.webp)

## Erste fachlich nutzbare Version

Gerader Rechteckträger mit vorgegebener Längsbewehrung, einer geschlossenen Bügelform und einem begrenzten Feldbereich. Die erste Version legt eine explizite Geometrie an und erstellt einen prüfbaren Listenauszug. Bemessungsentscheidungen bleiben bei der Tragwerksplanung.

## Daten aus KIONOV.plan

### Übernehmen

Betonbauteile, Querschnitte, lokale Achsen, Aussparungen, Anschlussgeometrie, Geschosse und Referenz auf den freigegebenen Tragwerksstand.

### Fachdaten ergänzen

REBAR ergänzt die fachlich vorgegebenen Bewehrungsanforderungen, Formen, Stabpositionen und Listen. Geometrie stammt auch bei einer Übergabe aus STRUCT aus der zugehörigen PLAN-Revision.

### Neue PLAN-Revision prüfen

Eine geänderte Öffnung verlangt die erneute Prüfung aller berührten Stäbe und Auszüge. Bei abweichendem Tragwerksstand keine automatische Neuverlegung.

### An PLAN zurückgeben

Bewehrungsansicht, markierte Kollisionen und Positionsverweise je Betonbauteil.

Der Einstieg bindet selectionWithContext an die PLAN-Revision. Die aktive Auswahl (UZ-04, D-17) ist der Startpunkt der Ansicht. Den inhaltlichen Umfang legt der Fachauftrag fest. Der Quelldatensatz bleibt unverändert. Eine bestätigte Rückgabe erzeugt eine eigene PLAN-Operation.

## Gemeinsame Arbeit mit Astra

> Teile die Bügel im Feld alle 15 cm ein. Behalte beide Randbügel bei.

Astra bindet den Auftrag an den markierten Feldbereich und wertet „alle 15 cm“ als exakten Achsabstand aus. Das Werkzeug verteilt nur bei erfüllbaren Randbedingungen. Sind Restmaße vorhanden, zeigt es Alternativen wie neu gewählten Abstand oder anderes Endmaß mit Auswirkungen. Ein Wechsel zu „höchstens 15 cm“ braucht eine neue Vorgabe.

### Korrektur im laufenden Auftrag

Ein manuell fixierter Bügel im Feld wird als Zwangspunkt übernommen. Nachträglich geänderte Auflagerbereiche bleiben bei Rücknahme des Feldauftrags unverändert. Veränderte Stäbe werden vor einer neuen Nummerierung ausgewiesen.

### Arbeitsstände und Entscheidungsrechte

Vorgabe empfangen → Bereich definiert → Verlegung entworfen → geometrisch geprüft → Liste zur Prüfung → ausgegeben. Ein neuer Querschnitt oder eine geänderte Deckung setzt abhängige Prüfergebnisse zurück.

Auswahl und Vorschau funktionieren auch per Tastatur und ohne Sprachdienst. Astra meldet den Abschluss erst nach Rückgabe des Fachwerkzeugs. Abbruch, Konflikt, Fehler und gesperrte Ausgabe sind getrennte Zustände. Für Rechte, Freigaben, Rücknahme und Modellwechsel gilt der [gemeinsame Vertrag](Anbindung.md).

## Fachobjekte und Schnittstellen

| Objekt | Vorgeschlagene Felder |
|---|---|
| Host | memberId, sourceRevision, section, localAxis, length, coverByFace |
| Shape | id, diameter, segments, bends, hookDefinition, steelRef |
| Distribution | host, startCentre, endCentre, spacing, rule, lockedEnds, exclusions |
| Bar | guid, shapeId, placement, mark, revision, sourceDistribution |
| ScheduleRow | mark, count, shapeHash, barIds, lengthRule, status |

layoutLinks(hostRev, distribution, shape) → placements, residual, conflicts. scheduleBars erzeugt Zeilen aus denselben Stabkennungen. Die Übergabe aus STRUCT enthält zunächst nur Geometrie und externe Freigabereferenz für die Vorgabe.

## Umsetzungsreihenfolge und Abnahme

### REBAR-01 · Träger und Vorgabe

Lokale Stabachse, Querschnitt, Deckungsbezug, Formparameter, Durchmesser und Bereich erfassen.

**Abnahmetest**

Eine Vorgabe außerhalb der Bauteilgrenze wird mit Bezug auf die Endachse abgewiesen. Ein unbezeichneter Abstand ohne Einheit wird nicht übernommen.

### REBAR-02 · Verteilung und Restmaß

Alle Achsen aus Start, Schritt und Endbedingung in ganzzahligen Millimetern ableiten. Vorhandene Randbügel wiederverwenden.

**Abnahmetest**

3.600 mm bei 150 mm ergeben 24 Abstände und 25 Positionen. Bei 3.650 mm bleiben 50 mm ungeklärt. Es gibt keine automatische Rundung und keine doppelten Randstäbe.

### REBAR-03 · Schnitt und Kollision

Schnitt und Modell aus denselben Achskurven und Durchmessern erzeugen. Gegen Längsstäbe, Bauteilgrenzen und hinterlegte Vorgaben prüfen.

**Abnahmetest**

Ein absichtlich in einen Längsstab verschobener Bügel führt zur markierten Kollision mit beiden Kennungen. Fehlende Biegeradien sperren einen fertigungstauglichen Auszug.

### REBAR-04 · Liste und Änderung

Gleiche definierte Stabformen mit Quellenkennungen bündeln. Geänderte Formen und gesperrte Positionen im Vergleich zeigen.

**Abnahmetest**

Im Beispielsatz springt die Zeile B-12 zu genau 25 Bügeln. Nach Rücknahme stehen die vorherigen Kennungen und die unveränderten Auflagerstäbe wieder zur Verfügung.

## Ansichten und Agentenaufträge

Die Bilder sind Zielbilder. Der erste Lieferumfang ist oben abgegrenzt. Auch spätere Funktionen sind hier visualisiert.

### [Bewehrungskorb](Bilder/KIONOV.rebar.webp)

**Bügel B-12** · UZ-04 · Feldbereich · Entwurf

> Teile die Bügel im Feld alle 15 cm ein. Behalte beide Randbügel bei.

Ich habe 24 Abstände und 25 Bügel zwischen den beiden Randpositionen eingezeichnet. Die Auflagerbereiche bleiben unverändert.

Nächste Handlung im Entwurf ist „Schnitt prüfen“.

### [Biegeliste](Bilder/KIONOV.rebar-liste.webp)

**Position B-12** · UZ-04 · Bügel · Teilstand

> Zeige mir alle Positionen, die sich mit der neuen Verteilung geändert haben.

Ich habe die Stückzahlen verglichen. B-12 steigt von 21 auf 25 Bügel. Für die endgültige Länge fehlt die bestätigte Hakenform.

Nächste Handlung im Entwurf ist „Form ergänzen“.

## Qualität und Ausbau

**Qualitätsmerkmale**

Abweichungen zwischen Verlegung und Liste, neu erzeugte Dubletten und erkannte Konflikte auf einem manuell durchgesehenen Referenzträger.

**Grenzen**

Keine automatische Auswahl der erforderlichen Bewehrungsmenge. Das Bild und die Positionszahl sind keine Biegeanweisung oder Freigabe für die Baustelle.

**Weitere Entwicklung**

Platten, Wände, Anschlussstäbe, Matten und Austausch mit Fertigungssystemen nach getrennten Biegeform- und Maschinenprüfungen aufnehmen.
