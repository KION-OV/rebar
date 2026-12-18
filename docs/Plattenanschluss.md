# Wand und Platte verbinden

Auf der Seite **Platten und Wände** werden die Anschlüsse im selben Entwurf wie die Flächen gespeichert. Für den Anschluss eine lotrechte Wand und eine Platte aus demselben STRUCT-Lauf auswählen. Den gemeinsamen Rand, die Wandseite, die lokale Richtung und den Kraftfluss anhand der Ansichten prüfen. Kontaktbreite und Exzentrizität sind bei teilweiser Auflagerung wichtig.

Die Anschlussrechnung verwendet die zugehörigen Elementkräfte und die bestätigte Grundbewehrung. Sie prüft die Bewehrung des Anschlusses und geometrische Konflikte. Nach Änderungen des Grundrasters, der Schnittgrößen oder der Zuordnung den Anschluss erneut rechnen. Ein fehlender Lastweg, D-Bereiche, eine unzureichende Verankerung und sonstige offene Angaben bleiben separat zu klären. Die Rechenmodelle bei örtlichen Kraftspitzen mit mehreren Netzen vergleichen.

**Anschlüsse und Kollisionen rechnen** aktualisiert die Auswertung. Für die separate Ausgabe aus einem gespeicherten Entwurf steht auch die Befehlszeile zur Verfügung.

```powershell
.\kionov-rebar.exe .\Haus.kplan --entwurf .\Bewehrung.json --plattenanschlussplan .\Anschluesse.html
```

Als Dateiendung sind auch `.json`, `.csv` und `.dxf` möglich. Einen neuen Ausgabenamen verwenden. Die Anschlussliste ist getrennt von Grundraster und Plattenschub zu kontrollieren.

## Vergleich der Grundbewehrung

Unter **Stabdurchmesser und Abstände vergleichen** zuerst den bestätigten Ausgangsstand wählen. Die Suche vergleicht dieselben ausgewählten Lagen mit je einem einheitlichen Durchmesser und Nennabstand. Der Vergleich gilt für die aktive Fläche, die Auswahl aus dem Gesamtmodell oder alle Flächen. Eingegebene engere Rastergrenzen bleiben erhalten. Maßgebend ist die Masse unter den geprüften Varianten. Nicht ausgeführte Nachweise sind weiterhin offen. Nach der Übernahme die neuen Querschnitte, lokale Achsen, Verankerung und Details prüfen und bestätigen.

Für Deutschland lässt sich die Begrenzung des Rissabstands für Einzelstäbe im Verbund nach [DIN EN 1992-1-1/NA, 7.3.4 (3)](https://www.niedersachsen.de/download/80807/Nds._MBl._Nr._37_2012_vom_30.10.2012_Anlagenband_37g.pdf#page=300) mit einem Beleg aktivieren. Sie gilt nur im Bereich der Gleichung (7.11). Die separate konservative Schrägrisskontrolle bleibt ungekürzt. Der Schubvergleich wird durch die Lagenwahl nicht aufgehoben.
