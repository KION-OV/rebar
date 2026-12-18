# Platten und Wände mit KIONOV.rebar

## Vom Gebäudemodell bis zum Stab

1. Dasselbe PLAN-Projekt wie in STRUCT öffnen. **Platten und Wände** wählen und unter **Schalen aus STRUCT importieren** den gespeicherten Analysebericht laden. Vor der Übernahme die Zuordnung der Flächen prüfen. Der Entwurf behält die lokalen Achsen, die Elementnummern, die Fallfaktoren und den Bezug zum Bericht.
2. Unter **Grundlage** den Baustahl mit Bezeichnung und Dichte festlegen. Lieferlänge, Land, Bundesland, Normausgaben und Projektbezug prüfen. Die automatisierte Übernahme ist für den linearen Schalenbericht mit `surfaceMembers` und `designBasis` der ersten Normgeneration vorgesehen.
3. Unter **Geometrie** Außenrand, Aussparungen, Achsen und Dicke prüfen. Importierte Geometrie in PLAN oder im Tragmodell korrigieren und nach einem neuen STRUCT-Lauf erneut übernehmen. Für eigene Flächen **Fläche anlegen** wählen, die Kontur in mm und den räumlichen Ursprung in m erfassen. Öffnungen als geschlossene Innenringe mit eigenem Rand anlegen. Die Software schließt jeden Ring.
4. Unter **Schnittgrößen** nach Kombination und Element suchen. Eine Zeile enthält gleichzeitig wirkende Membran-, Biege-, Drill- und Querkräfte je Meter. Zug ist positiv. Ein positives Biegemoment zieht an der Seite −Z. Bei manuellen Angaben gilt jede Zeile für das ganze Feld. Das ist bei örtlichen Konzentrationen zu beachten.
5. Unter **Bewehrung** Werkstoff, Richtungen, Betondeckung, Durchmesser, Teilungen, Randabstände und Nachweisparameter angeben. Die Achse der ersten Stabreihe lässt sich getrennt für jede Lage verschieben. Die [Rechenregeln](Flaechenstahl.md) beschreiben die Bemessung und die offenen Randbedingungen.
6. Unter **Durchstanzen** die Stützen, Einwirkungen und alle Nachweisparameter unabhängig prüfen. Der [Durchstanznachweis](Durchstanzen.md) nutzt die Plattenränder, Öffnungen und die tatsächlich angeordneten oberen Lagen. Eine fehlende Untersuchung bleibt offen.
7. **Eingaben und Bezugsachsen bestätigen**, dann **Fläche bemessen**. Unter **Plan und Nachweise** je Lage Verlegung und Bedarf prüfen. Der Mauszeiger über einem Dreieck zeigt die lokalen Ergebnisse. Überschrittene Werte, nicht berechenbare Stellen und ergänzend zu prüfende Punkte getrennt abarbeiten.

## Teilungen vergleichen

**Engere Teilungen vergleichen** rechnet auf dem bestätigten Feld bis zu 16 Stufen. Gewünschte Lagen, Schrittweite und kleinste zulässige Teilung angeben. Pro Stufe berechnet REBAR zunächst die Verlegung auf der realen Kontur. Es prüft dann den Querschnitt mit den tatsächlich vorhandenen Abständen und denselben Kombinationen. Gleiche Abstände werden nur einmal untersucht. Die Reihenfolge folgt der Stahlmasse der geraden Stäbe.

Der Vergleich kann eine Überschreitung der Flächenbemessung auflösen. Durchstanzen, Anschlussbewehrung, Deckung und Detailnachweise separat bewerten. Eine Übernahme ändert die Eingabe und erfordert eine neue Bestätigung. **Originalraster wiederherstellen** entfernt die zusätzliche Begrenzung.

## Öffnungen, Ränder und Deckung

Über **Ränder und Öffnungen** die [Randbedingungen und lokalen Zusatzpositionen](Randstahl.md) eingeben. Wenn noch keine Zusatzpositionen angelegt sind, kann die Software für rechteckige, achsparallele Öffnungen Ersatzstäbe vorschlagen. Sie zählt die unterbrochenen Achsen je Lage, verteilt die entsprechende Stahlfläche beidseits mit demselben Durchmesser und setzt die Zusatzstäbe mittig in geeignete Lücken. Die nutzbare Breite der Ersatzstreifen und die Verankerung bestimmen, ob sich eine solche Lösung geometrisch ausführen lässt. Bei Kollisionen oder zu wenig Platz bleiben die Eingaben unverändert. Anschließend Lastumlagerung und tatsächliche Randbedingungen prüfen und die bearbeiteten Positionen bestätigen.

Unter **Betondeckung** das [Expositionsprofil](Deckung.md) für beide Seiten, den Außenrand und jede einzelne Öffnung festlegen. Die aktuelle Verlegung liefert die kleinsten Abstände und Rücksprünge je Lage. Bei Zusatzstäben folgt je zusätzlichem Durchmesser eine weitere Gruppe. Die Brandachse bezieht sich auf den Grundstahl. Die Abstände an Außenrand und Öffnungen berücksichtigen eine konservative Kapsel um das gerade Stabende. Bei einer anderen Teilung zuerst die Randbewehrung und dann die Deckung abgleichen.

Der Vergleich engerer Teilungen bewertet allein die Grundverlegung. Im anschließenden Rechenlauf zählen bestätigte Zusatzstäbe zur Gesamtmasse, Stabzahl und Positionszahl.

## Ausgabe und Rückverfolgung

Das Programm schneidet jede Stabachse an Außenrand und Öffnungen, berücksichtigt Randabstände und gruppiert gerade Teilstücke nach Position. Nicht verlegbare Randstreifen, zu kurze Abschnitte und Überschreitungen der Lieferlänge gesondert untersuchen. Lage und Stablänge allein belegen keine ausreichende Verankerung.

- **HTML** enthält vier Lagenbilder, Mengen, Positionslisten, offene Punkte und die fachlichen Ergebnisse.
- **DXF** trennt die räumlichen Stabachsen nach Lage und Position. Bei Zusatzstäben werden Bogenachsen durch kurze Sehnen dargestellt.
- **CSV** enthält Einzelstäbe mit Endpunkten in m. Bei ergänzenden Positionen stehen auch Form, Achsverlauf, Verankerung und gegebenenfalls Biegerolle und Schenkel in der Tabelle. Maßgebend für die Bogenlänge ist der analytische Wert.
- **JSON** enthält die Ergebnisse für die maschinelle Weiterverwendung.

Im Programm unter **Plan und Nachweise** die gewünschte Datei für das berechnete Feld wählen. Für alle bestätigten Felder im gespeicherten Entwurf funktioniert auch der Stapelaufruf. Für jede Ausgabe einen eigenen Dateinamen wählen.

```powershell
kionov-rebar.exe Platte.kplan --entwurf Bewehrung.json --flaechenplan Flaechenplan.html
```

Der Import prüft unter anderem die Revision des PLAN-Projekts, die Zuordnung der Netzdreiecke und die Übereinstimmung der gewichteten Grundfälle mit dem Kombinationsergebnis. Er überträgt die Schnittgrößen als Tensoren in gemeinsame Flächenachsen. Bei einer geänderten Eingabe ist die bisherige Bestätigung ungültig. Eine lokal gespeicherte Kopie erkennt spätere Änderungen an einer unabhängigen STRUCT-Datei erst bei einem erneuten Abgleich.

Der Entwurf enthält die Rechengrundlage für die fachliche Bearbeitung. Er erteilt keine Ausführungsfreigabe. Die Eignung des Tragmodells, die örtliche Lasteinleitung, die konstruktive Durchbildung, die geltenden Nationalen Anhänge und die noch offenen Nachweise bleiben zu beurteilen.
