# Arbeitspakete für KIONOV.rebar

Die folgenden Pakete beschreiben den geplanten Ausbau. Ein Paket bleibt offen, bis sein Abnahmekriterium an der integrierten Anwendung geprüft wurde.

## Lokaler Entwicklungsstand

Der [Arbeitsablauf für eigene Projekte](../README.md#eigene-projekte) führt von der Eingabe mehrerer Träger bis zum Druck und zur CSV-Ausgabe. [P27](../README.md#ausprobieren) liefert die Referenzwerte der vier Pakete. Die [lokale Anbindung](Anbindung.md) trennt Testwerte, Freigabeverweise und den Prüfentwurf. Die produktive Abnahme mit PLAN und STRUCT steht aus.

## Gemeinsames Ziel

Ein freigegebenes Bauteil mit Achsen und Deckung aus PLAN und dem Bemessungsstand aus STRUCT verknüpfen. Jede Position muss auf ihren Quellstand verweisen.

## REBAR-01 · Träger und Vorgabe

Lokale Stabachse, Querschnitt, Deckungsbezug, Formparameter, Durchmesser und Bereich erfassen.

**Abnahme**

Eine Vorgabe außerhalb der Bauteilgrenze wird mit Bezug auf die Endachse abgewiesen. Ein unbezeichneter Abstand ohne Einheit wird nicht übernommen.

**Datenbezug**

PLAN · selectionWithContext

## REBAR-02 · Verteilung und Restmaß

Alle Achsen aus Start, Schritt und Endbedingung in ganzzahligen Millimetern ableiten. Vorhandene Randbügel wiederverwenden.

**Abnahme**

3.600 mm bei 150 mm ergeben 24 Abstände und 25 Positionen. Bei 3.650 mm bleiben 50 mm ungeklärt. Es gibt keine automatische Rundung und keine doppelten Randstäbe.

**Datenbezug**

PLAN · selectionWithContext

## REBAR-03 · Schnitt und Kollision

Schnitt und Modell aus denselben Achskurven und Durchmessern erzeugen. Gegen Längsstäbe, Bauteilgrenzen und hinterlegte Vorgaben prüfen.

**Abnahme**

Ein absichtlich in einen Längsstab verschobener Bügel führt zur markierten Kollision mit beiden Kennungen. Fehlende Biegeradien sperren einen fertigungstauglichen Auszug.

**Datenbezug**

PLAN · selectionWithContext

## REBAR-04 · Liste und Änderung

Gleiche definierte Stabformen mit Quellenkennungen bündeln. Geänderte Formen und gesperrte Positionen im Vergleich zeigen.

**Abnahme**

Im Beispielsatz springt die Zeile B-12 zu genau 25 Bügeln. Nach Rücknahme stehen die vorherigen Kennungen und die unveränderten Auflagerstäbe wieder zur Verfügung.

**Datenbezug**

PLAN · selectionWithContext
